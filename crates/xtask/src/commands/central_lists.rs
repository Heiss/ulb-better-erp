//! `cargo xtask central-lists`: a pull request that changes a central list
//! changes nothing else but stubs and documentation (`crate::central_lists`).

use crate::{central_lists, read_file};

pub const USAGE: &str = "<pr-number> <name-status.txt> [central-lists.txt]";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask central-lists {USAGE}")];
    let pr: u64 = args.first().ok_or_else(usage)?.parse().map_err(|_| usage())?;
    let changes = central_lists::with_added_texts(
        central_lists::parse_changes(&read_file(args.get(1).ok_or_else(usage)?)?),
        |path| std::fs::read_to_string(path).ok(),
    );
    let config = central_lists::parse_config(&read_file(args.get(2).map_or("central-lists.txt", String::as_str))?)
        .map_err(|error| vec![error])?;
    let problems = central_lists::check(&config, pr, &changes);
    problems.is_empty().then_some(()).ok_or(problems)
}
