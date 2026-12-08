//! `cargo xtask compose-state`: after `up`, every container runs (healthy
//! where it has a health check) or has exited with code 0.

use crate::{compose, read_file};

pub const USAGE: &str = "<ps.json>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask compose-state {USAGE}")])?;
    let problems = compose::check_state(&read_file(path)?);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("xtask-state-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn healthy_containers_pass_and_failed_ones_fail() {
        let ok = write("ok", r#"{"Service":"app","State":"running","Health":"healthy","ExitCode":0}"#);
        assert_eq!(run(&[ok]), Ok(()));
        let failed = write("failed", r#"{"Service":"seed","State":"exited","Health":"","ExitCode":1}"#);
        assert_eq!(run(&[failed]).unwrap_err().len(), 1);
    }

    #[test]
    fn missing_argument_or_file_fails() {
        assert_eq!(run(&[]).unwrap_err(), vec![format!("usage: cargo xtask compose-state {USAGE}")]);
        assert_eq!(run(&["/nonexistent/ps.json".to_owned()]).unwrap_err().len(), 1);
    }
}
