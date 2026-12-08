//! `cargo xtask conflict-markers`: no merge conflict markers in the listed
//! files (`crate::conflict_markers`). Files that are gone or not text are
//! skipped.

use crate::{conflict_markers, read_file};

pub const USAGE: &str = "<files.txt>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let list = read_file(args.first().ok_or_else(|| vec![format!("usage: cargo xtask conflict-markers {USAGE}")])?)?;
    let files: Vec<(String, String)> = list
        .lines()
        .filter_map(|path| std::fs::read_to_string(path).ok().map(|text| (path.to_owned(), text)))
        .collect();
    let problems = conflict_markers::check(&files);
    problems.is_empty().then_some(()).ok_or(problems)
}
