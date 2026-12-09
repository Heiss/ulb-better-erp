//! `cargo xtask log-append-only <name-status.txt>`: no entry of `okf/log/`
//! is changed or removed (`crate::log::changed_entries`); the file holds
//! `git diff --name-status <base> HEAD`.

use crate::{log, read_file};

pub const USAGE: &str = "<name-status.txt>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask log-append-only {USAGE}")])?;
    let problems = log::changed_entries(&read_file(path)?);
    problems.is_empty().then_some(()).ok_or(problems)
}
