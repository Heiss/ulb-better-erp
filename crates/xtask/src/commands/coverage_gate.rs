//! `cargo xtask coverage-gate`: line coverage of the changed files and of the
//! workspace from a cargo-llvm-cov report, against `coverage-floors.txt`.

use crate::{coverage, mutation, read_file};

pub const USAGE: &str = "<llvm-cov.json> [changed.txt] [floors]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args.first().ok_or_else(|| vec![format!("usage: cargo xtask coverage-gate {USAGE}")])?;
    let report: serde_json::Value =
        serde_json::from_str(&read_file(path)?).map_err(|error| vec![error.to_string()])?;
    let root = std::env::current_dir().map_err(|error| vec![error.to_string()])?;
    let (files, _) = coverage::read(&report, &root.to_string_lossy()).map_err(|error| vec![error])?;
    let changed: Vec<String> = match args.get(1) {
        Some(path) => read_file(path)?
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect(),
        None => Vec::new(),
    };
    let floors = mutation::parse_floors(&read_file(args.get(2).map_or("coverage-floors.txt", String::as_str))?)
        .map_err(|error| vec![error])?;
    let exempt = coverage::exempt_files(&files, |path| std::fs::read_to_string(root.join(path)).ok());
    for path in &exempt {
        eprintln!("{path}: model-only or thin wrapper, exempt");
    }
    let total = coverage::counted_total(&files, &floors, &exempt);
    eprintln!("workspace: {:.1} % of lines", total.percent());
    let problems = coverage::check(&files, total, &changed, &floors, &exempt);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
