//! `cargo xtask renovate-alive <issues.json> --since <time>`: whether
//! Renovate's Dependency Dashboard exists and was updated since `<time>`
//! (`crate::renovate`).

use crate::{read_file, renovate};

pub const USAGE: &str = "<issues.json> --since <YYYY-MM-DDTHH:MM:SSZ>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let usage = || vec![format!("usage: cargo xtask renovate-alive {USAGE}")];
    let [path, flag, since] = args else {
        return Err(usage());
    };
    if flag != "--since" {
        return Err(usage());
    }
    let issues: serde_json::Value =
        serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
    renovate::check(&issues, since).map_err(|problem| vec![problem])
}
