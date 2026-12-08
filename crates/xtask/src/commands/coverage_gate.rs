//! `cargo xtask coverage-gate`: line coverage of the changed files and of the
//! workspace from a cargo-llvm-cov report, against `coverage-floors.txt` and
//! every `crates/<crate>/coverage-floors.txt` and
//! `crates/bundles/<bundle>/coverage-floors.txt` (paths from the repository
//! root), so a crate keeps its floors without editing the shared file.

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
    let floors = match args.get(2) {
        Some(path) => mutation::parse_floors(&read_file(path)?).map_err(|error| vec![error])?,
        None => all_floors()?,
    };
    let total = coverage::counted_total(&files, &floors);
    eprintln!("workspace: {:.1} % of lines", total.percent());
    let problems = coverage::check(&files, total, &changed, &floors);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

/// The root floors file merged with the floors files of the crates.
fn all_floors() -> Result<std::collections::BTreeMap<String, f64>, Vec<String>> {
    let mut paths = vec!["coverage-floors.txt".to_owned()];
    for dir in ["crates", "crates/bundles"] {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let mut found: Vec<String> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path().join("coverage-floors.txt"))
            .filter(|path| path.is_file())
            .map(|path| path.display().to_string())
            .collect();
        found.sort();
        paths.extend(found);
    }
    let mut floors = std::collections::BTreeMap::new();
    for path in paths {
        floors.extend(mutation::parse_floors(&read_file(&path)?).map_err(|error| vec![format!("{path}: {error}")])?);
    }
    Ok(floors)
}
