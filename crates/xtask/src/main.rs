//! Repository checks: `cargo xtask <check>`. Each check prints its findings
//! to stderr and exits with 1 when there is any.

mod changes;
mod classes;
mod coverage;
mod frontmatter;
mod log;
mod mutation;
mod queue;
mod ratchet;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <check-changes | check-classes | check-log | mutation-gate <outcomes.json>... [--floors <file>] | coverage-gate <llvm-cov.json> [changed.txt] [floors] | ratchet <base-floors> <head-floors> | queue [options]>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check-changes") => check_dir("changes", |_, text| changes::check_fragment(text)),
        Some("check-classes") => check_classes(),
        Some("check-log") => check_dir("okf/log", log::check_entry),
        Some("mutation-gate") => mutation_gate(&args[1..]),
        Some("coverage-gate") => coverage_gate(args.get(1), args.get(2), args.get(3)),
        Some("ratchet") => ratchet(args.get(1), args.get(2)),
        Some("queue") => queue::run(&args[1..]),
        _ => Err(vec![USAGE.to_owned()]),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for problem in problems {
                eprintln!("{problem}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Runs `check` on every Markdown file of `dir` except `README.md`.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the convention is lower-case .md"
)]
fn check_dir(dir: &str, check: impl Fn(&str, &str) -> Vec<String>) -> Result<(), Vec<String>> {
    let entries = fs::read_dir(dir).map_err(|error| vec![format!("{dir}: {error}")])?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md") && name != "README.md")
        .collect();
    names.sort();
    let problems: Vec<String> = names
        .iter()
        .flat_map(|name| {
            let path = Path::new(dir).join(name);
            match fs::read_to_string(&path) {
                Ok(text) => check(name, &text),
                Err(error) => vec![error.to_string()],
            }
            .into_iter()
            .map(move |problem| format!("{}: {problem}", path.display()))
        })
        .collect();
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

/// Every model under `src/` and `crates/` (but `crates/xtask`) declares its
/// information class.
fn check_classes() -> Result<(), Vec<String>> {
    let mut files = Vec::new();
    for root in ["src", "crates"] {
        collect_rust_files(Path::new(root), &mut files).map_err(|error| vec![format!("{root}: {error}")])?;
    }
    files.sort();
    let problems = classes::check(&files);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn collect_rust_files(dir: &Path, files: &mut Vec<(String, String)>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path == Path::new("crates/xtask") || path.ends_with("target") {
            continue;
        }
        if path.is_dir() {
            collect_rust_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push((path.display().to_string(), fs::read_to_string(&path)?));
        }
    }
    Ok(())
}

/// `mutation-gate <outcomes.json>... [--floors <file>]`: the shard reports of
/// one run, merged, against the total threshold and the per-file floors.
fn mutation_gate(args: &[String]) -> Result<(), Vec<String>> {
    let mut reports = Vec::new();
    let mut floors_path = "mutation-floors.txt";
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--floors" {
            floors_path = rest.next().ok_or_else(|| vec![USAGE.to_owned()])?;
        } else {
            reports.push(arg);
        }
    }
    if reports.is_empty() {
        return Err(vec![USAGE.to_owned()]);
    }
    let floors = mutation::parse_floors(&read_file(floors_path)?).map_err(|error| vec![error])?;
    let mut parts = Vec::new();
    for path in reports {
        let report: serde_json::Value =
            serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
        parts.push(mutation::tally(&report).map_err(|error| vec![format!("{path}: {error}")])?);
    }
    let files = mutation::merge(parts);
    let mut problems = mutation::check(&files, &floors);
    problems.extend(mutation::check_total(&files));
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn read_file(path: &str) -> Result<String, Vec<String>> {
    fs::read_to_string(path).map_err(|error| vec![format!("{path}: {error}")])
}

fn coverage_gate(
    report: Option<&String>,
    changed: Option<&String>,
    floors: Option<&String>,
) -> Result<(), Vec<String>> {
    let report: serde_json::Value = serde_json::from_str(&read_file(report.ok_or_else(|| vec![USAGE.to_owned()])?)?)
        .map_err(|error| vec![error.to_string()])?;
    let root = std::env::current_dir().map_err(|error| vec![error.to_string()])?;
    let (files, _) = coverage::read(&report, &root.to_string_lossy()).map_err(|error| vec![error])?;
    let changed: Vec<String> = match changed {
        Some(path) => read_file(path)?
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect(),
        None => Vec::new(),
    };
    let floors = mutation::parse_floors(&read_file(floors.map_or("coverage-floors.txt", String::as_str))?)
        .map_err(|error| vec![error])?;
    let total = coverage::counted_total(&files, &floors);
    eprintln!("workspace: {:.1} % of lines", total.percent());
    let problems = coverage::check(&files, total, &changed, &floors);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn ratchet(base: Option<&String>, head: Option<&String>) -> Result<(), Vec<String>> {
    let parse = |path: Option<&String>| -> Result<_, Vec<String>> {
        mutation::parse_floors(&read_file(path.ok_or_else(|| vec![USAGE.to_owned()])?)?).map_err(|error| vec![error])
    };
    let problems = ratchet::check(&parse(base)?, &parse(head)?);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
