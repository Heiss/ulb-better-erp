//! `cargo xtask abuse-tests`: every "Abuse potential" section of the tracked
//! OKF pages is completed and names tests that exist (`crate::abuse_tests`).

use std::collections::BTreeSet;

use crate::{abuse_tests, read_file};

pub const USAGE: &str = "<files.txt>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let list = read_file(args.first().ok_or_else(|| vec![format!("usage: cargo xtask abuse-tests {USAGE}")])?)?;
    let paths: BTreeSet<String> = list.lines().map(str::to_owned).collect();
    let read = |suffix: &str, prefix: &str| -> Vec<(String, String)> {
        paths
            .iter()
            .filter(|path| path.starts_with(prefix) && path.ends_with(suffix))
            .filter_map(|path| std::fs::read_to_string(path).ok().map(|text| (path.clone(), text)))
            .collect()
    };
    let functions: BTreeSet<String> = read(".rs", "")
        .iter()
        .flat_map(|(_, text)| abuse_tests::functions(text))
        .collect();
    let problems = abuse_tests::check(&read(".md", "okf/"), &paths, &functions);
    problems.is_empty().then_some(()).ok_or(problems)
}
