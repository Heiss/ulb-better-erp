//! The thin shell around gh, git and cargo-mutants: no logic of the search.
//! Excluded from mutation (`.cargo/mutants.toml`) and listed at 0 in
//! `coverage-floors.txt` like the entry points; the logic is tested in
//! `tests.rs` with a fake API.

use super::{Outcome, Plan, Rest, bisect, issue_text, plan, pull_of};
use crate::mutation;
use serde_json::Value;
use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

const USAGE: &str = "usage: cargo xtask night-culprit <plan <run-id> | bisect <plan.json> | issue <result.json>>";

/// `gh api <path>`.
struct Gh;

fn gh(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("gh")
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("gh: {error}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!("gh {}: failed", args.join(" ")))
    }
}

impl Rest for Gh {
    fn get(&self, path: &str) -> Result<Value, String> {
        serde_json::from_slice(&gh(&["api", path])?).map_err(|error| format!("gh api {path}: {error}"))
    }

    fn text(&self, path: &str) -> Result<String, String> {
        Ok(String::from_utf8_lossy(&gh(&["api", path])?).into_owned())
    }
}

fn repo() -> Result<String, String> {
    std::env::var("GITHUB_REPOSITORY").map_err(|_| "GITHUB_REPOSITORY is not set".to_owned())
}

fn ok(command: &mut Command) -> bool {
    command.status().is_ok_and(|status| status.success())
}

/// Whether the plan's files miss their floor at `commit` (the checkout moves there).
fn fails_at(commit: &str, found: &Plan) -> bool {
    if !ok(Command::new("git").args(["checkout", "--quiet", "--detach", commit])) {
        return true;
    }
    let out = std::env::temp_dir().join("night-culprit-mutants");
    let _ = fs::remove_dir_all(&out);
    let mut mutants = Command::new("cargo");
    mutants
        .args(["mutants", "--workspace", "--no-shuffle", "--output"])
        .arg(&out);
    for file in &found.files {
        mutants.args(["--file", file]);
    }
    // Exit 2 means missed mutants: judged by the floors below.
    match mutants.status().ok().and_then(|status| status.code()) {
        Some(0 | 2) => {}
        _ => return true,
    }
    let report = fs::read_to_string(out.join("mutants.out/outcomes.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let floors = fs::read_to_string("mutation-floors.txt")
        .ok()
        .and_then(|text| mutation::parse_floors(&text).ok());
    let (Some(report), Some(floors)) = (report, floors) else {
        return true;
    };
    let Ok(files) = mutation::tally(&report) else {
        return true;
    };
    let named: std::collections::BTreeMap<_, _> = files
        .into_iter()
        .filter(|(file, _)| found.files.contains(file))
        .collect();
    !mutation::check(&named, &floors).is_empty()
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))
}

fn print(value: &impl serde::Serialize) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|error| error.to_string())?;
    writeln!(std::io::stdout().lock(), "{text}").map_err(|error| error.to_string())
}

/// Opens the issue of the search, or replaces the one that is open.
fn publish(repo: &str, outcome: &Outcome) -> Result<(), String> {
    let (title, body) = issue_text(outcome);
    let open = Gh.get(&format!("repos/{repo}/issues?state=open&per_page=100"))?;
    let number = open.as_array().and_then(|issues| {
        issues
            .iter()
            .find(|issue| issue["body"].as_str().is_some_and(|text| text.contains(super::MARKER)))
            .and_then(|issue| issue["number"].as_u64())
    });
    let title = format!("title={title}");
    let body = format!("body={body}");
    match number {
        Some(number) => {
            gh(&[
                "api",
                "-X",
                "PATCH",
                &format!("repos/{repo}/issues/{number}"),
                "-f",
                &title,
                "-f",
                &body,
            ])?;
        }
        None => {
            gh(&[
                "api",
                "-X",
                "POST",
                &format!("repos/{repo}/issues"),
                "-f",
                &title,
                "-f",
                &body,
                "-f",
                "labels[]=blocks-ci",
            ])?;
        }
    }
    Ok(())
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("plan"), Some(run_id)) => print(&plan(&Gh, &repo()?, run_id)?),
        (Some("bisect"), Some(path)) => {
            let found: Plan = read_json(path)?;
            let (culprit, steps) = if found.files.is_empty() {
                (None, Vec::new())
            } else {
                bisect(&found.commits, |commit| fails_at(commit, &found))
            };
            let repo = repo()?;
            let pull = culprit.as_deref().and_then(|commit| pull_of(&Gh, &repo, commit));
            print(&Outcome {
                plan: found,
                culprit,
                steps,
                pull,
            })
        }
        (Some("issue"), Some(path)) => publish(&repo()?, &read_json(path)?),
        _ => Err(USAGE.to_owned()),
    }
}
