//! `cargo xtask ratchet`: floors in the head floors file never fall below
//! the base floors file.

use crate::{mutation, read_file};

pub const USAGE: &str = "<base-floors> <head-floors>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let parse = |path: Option<&String>| -> Result<_, Vec<String>> {
        let path = path.ok_or_else(|| vec![format!("usage: cargo xtask ratchet {USAGE}")])?;
        mutation::parse_floors(&read_file(path)?).map_err(|error| vec![error])
    };
    // Strict for the coverage floors, whose exceptions the gate verifies;
    // the mutation floors are measured baselines (okf/ops/ci.md).
    let strict = args.get(1).is_some_and(|head| head.ends_with("coverage-floors.txt"));
    let problems = crate::ratchet::check(&parse(args.first())?, &parse(args.get(1))?, strict);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
