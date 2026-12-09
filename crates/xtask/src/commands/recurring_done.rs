//! `cargo xtask recurring-done`: a pull request from the branch of a
//! recurring task adds its done record (`crate::queue::recurring`,
//! okf/ops/recurring.md).

use crate::read_file;

pub const USAGE: &str = "<branch> <added-files.txt>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask recurring-done {USAGE}")];
    let branch = args.first().ok_or_else(usage)?;
    let added: Vec<(String, String)> = read_file(args.get(1).ok_or_else(usage)?)?
        .lines()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(|path| (path.to_owned(), std::fs::read_to_string(path).unwrap_or_default()))
        .collect();
    crate::queue::recurring::check_closes(branch, &added).map_err(|error| vec![error])
}
