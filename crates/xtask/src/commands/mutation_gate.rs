//! `cargo xtask mutation-gate`: the shard reports of one cargo-mutants run,
//! merged, against the total threshold and the per-file floors.

use crate::{mutation, read_file};

pub const USAGE: &str = "<outcomes.json>... [--floors <file>] [--shard-timeout-minutes <n>]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask mutation-gate {USAGE}")];
    let mut reports = Vec::new();
    let mut floors_path = "mutation-floors.txt";
    let mut timeout_minutes: Option<u32> = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--floors" {
            floors_path = rest.next().ok_or_else(usage)?;
        } else if arg == "--shard-timeout-minutes" {
            let value = rest.next().ok_or_else(usage)?;
            timeout_minutes = Some(value.parse().map_err(|_| usage())?);
        } else {
            reports.push(arg);
        }
    }
    if reports.is_empty() {
        return Err(usage());
    }
    let floors = mutation::parse_floors(&read_file(floors_path)?).map_err(|error| vec![error])?;
    let mut parts = Vec::new();
    let mut slow = Vec::new();
    for path in reports {
        let report: serde_json::Value =
            serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
        if let Some(minutes) = timeout_minutes {
            let spent = mutation::seconds(&report).map_err(|error| vec![format!("{path}: {error}")])?;
            slow.extend(mutation::check_budget(path, spent, minutes));
        }
        parts.push(mutation::tally(&report).map_err(|error| vec![format!("{path}: {error}")])?);
    }
    let files = mutation::merge(parts);
    let mut problems = mutation::check(&files, &floors);
    problems.extend(mutation::check_total(&files));
    problems.extend(slow);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
