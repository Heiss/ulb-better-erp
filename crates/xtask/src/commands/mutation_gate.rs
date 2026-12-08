//! `cargo xtask mutation-gate`: per-file floors of a cargo-mutants report.

use std::fs;

use crate::mutation;

pub const USAGE: &str = "<outcomes.json> [floors]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let read = |path: &str| fs::read_to_string(path).map_err(|error| vec![format!("{path}: {error}")]);
    let report_path = args.first().ok_or_else(|| vec![format!("usage: cargo xtask mutation-gate {USAGE}")])?;
    let report: serde_json::Value =
        serde_json::from_str(&read(report_path)?).map_err(|error| vec![error.to_string()])?;
    let floors_text = read(args.get(1).map_or("mutation-floors.txt", String::as_str))?;
    let floors = mutation::parse_floors(&floors_text).map_err(|error| vec![error])?;
    let files = mutation::tally(&report).map_err(|error| vec![error])?;
    let problems = mutation::check(&files, &floors);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
