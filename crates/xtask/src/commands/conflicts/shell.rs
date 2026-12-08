//! The shell part of `cargo xtask conflicts`: files, open pull requests from
//! the GitHub API (`gh`), their heads and `git merge-tree`. Covered by the CI
//! job that runs it, not by unit tests; every `shell.rs` is excluded from
//! mutation (.cargo/mutants.toml).

use std::fs;
use std::io::Write as _;
use std::process::Command;

use super::model::{self, Conflict, Pr};
use super::parse_options;

/// A pull request and the local ref of its head.
pub struct Head {
    pub pr: Pr,
    pub git_ref: String,
    /// The files of its own diff against its base.
    pub files: Vec<String>,
}

fn exec(program: &str, args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program}: {error}"))
}

/// The open pull requests of `repo` (`owner/name`), by number.
///
/// # Errors
/// `gh` fails or answers with something else than a list of pull requests.
pub fn open_prs(repo: &str) -> Result<Vec<Pr>, String> {
    let mut prs = Vec::new();
    for page in 1.. {
        let path = format!("repos/{repo}/pulls?state=open&per_page=100&page={page}");
        let output = exec("gh", &["api", &path])?;
        if !output.status.success() {
            return Err(format!(
                "gh api {path}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let list: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
        let items = list.as_array().ok_or("gh api: no list")?;
        for item in items {
            prs.push(Pr {
                number: item["number"].as_u64().ok_or("pull request without number")?,
                created_at: item["created_at"].as_str().unwrap_or_default().to_owned(),
                draft: item["draft"].as_bool().unwrap_or(false),
            });
        }
        if items.len() < 100 {
            break;
        }
    }
    prs.sort_by_key(|pr| pr.number);
    Ok(prs)
}

/// The files of the own diff of pull request `number`.
///
/// # Errors
/// `gh` fails or answers with something else than a list of files.
fn pr_files(repo: &str, number: u64) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    for page in 1.. {
        let path = format!("repos/{repo}/pulls/{number}/files?per_page=100&page={page}");
        let output = exec("gh", &["api", &path])?;
        if !output.status.success() {
            return Err(format!(
                "gh api {path}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let list: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
        let items = list.as_array().ok_or("gh api: no list")?;
        files.extend(
            items
                .iter()
                .filter_map(|item| item["filename"].as_str().map(str::to_owned)),
        );
        if items.len() < 100 {
            break;
        }
    }
    Ok(files)
}

/// Fetches the head of every pull request into `refs/xtask-conflicts/<n>`.
///
/// # Errors
/// `git fetch` fails.
pub fn fetch_heads(repo: &str, prs: Vec<Pr>) -> Result<Vec<Head>, String> {
    if prs.is_empty() {
        return Ok(Vec::new());
    }
    let specs: Vec<String> = prs
        .iter()
        .map(|pr| format!("+refs/pull/{0}/head:refs/xtask-conflicts/{0}", pr.number))
        .collect();
    let mut args = vec!["fetch", "--quiet", "--no-tags", "origin"];
    args.extend(specs.iter().map(String::as_str));
    let output = exec("git", &args)?;
    if !output.status.success() {
        return Err(format!("git fetch: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    prs.into_iter()
        .map(|pr| {
            let files = pr_files(repo, pr.number)?;
            Ok(Head {
                git_ref: format!("refs/xtask-conflicts/{}", pr.number),
                pr,
                files,
            })
        })
        .collect()
}

/// The files in which `a` and `b` conflict; empty when they merge cleanly.
///
/// # Errors
/// `git merge-tree` fails for another reason than a conflict.
pub fn conflicting_files(a: &str, b: &str) -> Result<Vec<String>, String> {
    let output = exec(
        "git",
        &["merge-tree", "--write-tree", "--name-only", "--no-messages", a, b],
    )?;
    match output.status.code() {
        Some(0) => Ok(Vec::new()),
        Some(1) => Ok(model::conflicted_files(&String::from_utf8_lossy(&output.stdout))),
        _ => Err(format!(
            "git merge-tree {a} {b}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}

/// Every pair of heads that conflicts.
///
/// # Errors
/// See [`conflicting_files`].
pub fn conflicts(heads: &[Head]) -> Result<Vec<Conflict>, String> {
    let mut found = Vec::new();
    for (index, first) in heads.iter().enumerate() {
        for second in &heads[index + 1..] {
            let files = model::own_edits(
                conflicting_files(&first.git_ref, &second.git_ref)?,
                &first.files,
                &second.files,
            );
            if !files.is_empty() {
                found.push(Conflict {
                    a: first.pr.number,
                    b: second.pr.number,
                    files,
                });
            }
        }
    }
    Ok(found)
}

/// `cargo xtask conflicts`.
///
/// # Errors
/// The findings that fail `--pr`, or a failing tool.
pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let options = parse_options(args).map_err(|error| vec![error])?;
    let config_path = options.config.as_deref().unwrap_or("merge-conflicts.txt");
    let config_text = fs::read_to_string(config_path).map_err(|error| vec![format!("{config_path}: {error}")])?;
    let config = model::parse_config(&config_text).map_err(|error| vec![format!("{config_path}: {error}")])?;
    let repo = options
        .repo
        .or_else(|| std::env::var("GITHUB_REPOSITORY").ok())
        .unwrap_or_else(|| "ulb-better-erp/ulb-better-erp".to_owned());
    let heads = fetch_heads(&repo, open_prs(&repo).map_err(|e| vec![e])?).map_err(|e| vec![e])?;
    let conflicts = conflicts(&heads).map_err(|e| vec![e])?;
    let prs: Vec<model::Pr> = heads.into_iter().map(|head| head.pr).collect();
    let problems = options
        .pr
        .map_or_else(Vec::new, |pr| model::failures(pr, &prs, &conflicts, &config));
    let report = model::render(&prs, &conflicts, &config, &problems);
    write_report(options.summary.as_deref(), &report).map_err(|e| vec![e])?;
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

/// Appends the report to `summary`, or writes it to stdout.
fn write_report(summary: Option<&str>, report: &str) -> Result<(), String> {
    match summary {
        Some(path) => fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(report.as_bytes()))
            .map_err(|error| format!("{path}: {error}")),
        None => std::io::stdout()
            .write_all(report.as_bytes())
            .map_err(|error| error.to_string()),
    }
}
