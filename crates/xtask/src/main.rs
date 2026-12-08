//! Repository checks: `cargo xtask <check>`. Each check prints its findings
//! to stderr and exits with 1 when there is any.

mod changes;
mod frontmatter;
mod image;
mod log;
mod mutation;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <check-changes | check-log | mutation-gate <outcomes.json> [floors] | image-check <inspect.json> [budgets.json]>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check-changes") => check_dir("changes", |_, text| changes::check_fragment(text)),
        Some("check-log") => check_dir("okf/log", log::check_entry),
        Some("mutation-gate") => mutation_gate(args.get(1), args.get(2)),
        Some("image-check") => image_check(args.get(1), args.get(2)),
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

fn mutation_gate(report: Option<&String>, floors: Option<&String>) -> Result<(), Vec<String>> {
    let read = |path: &str| fs::read_to_string(path).map_err(|error| vec![format!("{path}: {error}")]);
    let report_path = report.ok_or_else(|| vec![USAGE.to_owned()])?;
    let report: serde_json::Value =
        serde_json::from_str(&read(report_path)?).map_err(|error| vec![error.to_string()])?;
    let floors_text = read(floors.map_or("mutation-floors.txt", String::as_str))?;
    let floors = mutation::parse_floors(&floors_text).map_err(|error| vec![error])?;
    let files = mutation::tally(&report).map_err(|error| vec![error])?;
    let problems = mutation::check(&files, &floors);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn read_json(path: &str) -> Result<serde_json::Value, Vec<String>> {
    let text = fs::read_to_string(path).map_err(|error| vec![format!("{path}: {error}")])?;
    serde_json::from_str(&text).map_err(|error| vec![format!("{path}: {error}")])
}

fn image_check(inspect: Option<&String>, budgets: Option<&String>) -> Result<(), Vec<String>> {
    let inspect = read_json(inspect.ok_or_else(|| vec![USAGE.to_owned()])?)?;
    let budget =
        image::budget(&read_json(budgets.map_or("budgets.json", String::as_str))?).map_err(|error| vec![error])?;
    let problems = image::check(&inspect, budget);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
