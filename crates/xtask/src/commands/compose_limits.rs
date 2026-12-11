//! `cargo xtask compose-limits`: every Compose service has a memory limit
//! and the limits stay within the budget (`okf/ops/docker.md`); no service
//! runs `migrate` directly (MIG-06, `okf/ops/migrations.md`); no read-only
//! service gets inline config or secret content (#277); every directory
//! the image hands to the app is mounted (`compose::storage`).

use crate::{compose, read_file};

pub const USAGE: &str = "<config.json> [budgets.json]";

fn json(path: &str) -> Result<serde_json::Value, Vec<String>> {
    serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])
}

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let config = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask compose-limits {USAGE}")])?;
    let config = json(config)?;
    let budgets = args.get(1).map_or("budgets.json", String::as_str);
    let budget = compose::budget(&json(budgets)?).map_err(|error| vec![error])?;
    let mut problems = compose::check_limits(&config, budget);
    problems.extend(compose::check_migrate(&config));
    problems.extend(compose::check_read_only_mounts(&config));
    problems.extend(compose::storage::check(&config, compose::storage::DOCKERFILE));
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("xtask-limits-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    }

    const CONFIG: &str = r#"{"services": {"app": {"deploy": {"resources": {"limits": {"memory": "100"}}}}}}"#;

    #[test]
    fn limits_within_the_budget_pass() {
        let args = [write("ok", CONFIG), write("budget-ok", r#"{"compose_memory_limit_bytes": 100}"#)];
        assert_eq!(run(&args), Ok(()));
    }

    #[test]
    fn findings_and_bad_input_fail() {
        let args = [write("over", CONFIG), write("budget-small", r#"{"compose_memory_limit_bytes": 99}"#)];
        assert!(run(&args).unwrap_err()[0].starts_with("memory limits add up to 100 bytes"));
        let args = [write("ok2", CONFIG), write("budget-bad", "{}")];
        assert_eq!(run(&args).unwrap_err().len(), 1);
        let broken = write("broken", "not json");
        assert!(run(std::slice::from_ref(&broken)).unwrap_err()[0].starts_with(&broken));
        assert_eq!(run(&[]).unwrap_err(), vec![format!("usage: cargo xtask compose-limits {USAGE}")]);
    }
}
