//! `cargo xtask image-check`: the container image against `okf/ops/docker.md`.

use crate::{image, read_file};

pub const USAGE: &str = "<inspect.json> [budgets.json]";

fn json(path: &str) -> Result<serde_json::Value, Vec<String>> {
    serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])
}

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let inspect = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask image-check {USAGE}")])?;
    let budgets = args.get(1).map_or("budgets.json", String::as_str);
    let budget = image::budget(&json(budgets)?).map_err(|error| vec![error])?;
    let problems = image::check(&json(inspect)?, budget);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}
