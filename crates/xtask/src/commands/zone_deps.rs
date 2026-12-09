//! `cargo xtask zone-deps`: the N build contains no crate of zone V3
//! (`crate::zone_deps`). Reads the output of
//! `cargo metadata --format-version 1` (default features).

use crate::{read_file, zone_deps};

pub const USAGE: &str = "<metadata.json>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args.first().ok_or_else(|| vec![format!("usage: cargo xtask zone-deps {USAGE}")])?;
    let metadata: serde_json::Value =
        serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
    let problems = zone_deps::check(&metadata);
    problems.is_empty().then_some(()).ok_or(problems)
}
