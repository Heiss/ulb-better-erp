//! `cargo xtask stuck-merges`: open pull requests that are ready to merge
//! but not in the merge queue (`crate::stuck_merges`, okf/ops/stuck-merges.md).
//! Prints the issue body; fails when any pull request is stuck.

use crate::{print, read_file, stuck_merges};

pub const USAGE: &str = "<graphql.json> <before: YYYY-MM-DDTHH:MM:SSZ>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let [json, before] = args else {
        return Err(vec![format!("usage: cargo xtask stuck-merges {USAGE}")]);
    };
    let stuck = stuck_merges::find(&read_file(json)?, before).map_err(|error| vec![error])?;
    match stuck_merges::report(&stuck) {
        None => Ok(()),
        Some(body) => {
            print(&body)?;
            Err(vec![format!("{} pull request(s) ready but not in the merge queue", stuck.len())])
        }
    }
}
