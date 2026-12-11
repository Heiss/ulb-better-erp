//! `cargo xtask runner-lost <jobs.json>`: exits 0 when every failed job of a
//! run lost its runner (`crate::runner_lost`).

use crate::{read_file, runner_lost};

pub const USAGE: &str = "<jobs.json>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let [path] = args else {
        return Err(vec![format!("usage: cargo xtask runner-lost {USAGE}")]);
    };
    let jobs: serde_json::Value =
        serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
    runner_lost::check(&jobs)
}
