//! `cargo xtask compose-zones`: the zones N and V3 of the Compose setup
//! stay apart and trust exactly their proxies (`okf/ops/docker.md`).

use crate::{compose, read_file};

pub const USAGE: &str = "<config.json>";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask compose-zones {USAGE}")])?;
    let config: serde_json::Value =
        serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
    let problems = compose::zones::check(&config);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("xtask-zones-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn findings_and_bad_input_fail() {
        let unlabelled = write("unlabelled", r#"{"services": {"app": {}}}"#);
        assert_eq!(
            run(std::slice::from_ref(&unlabelled)),
            Err(vec!["service `app` has no label `ulb.zone` (n or v3)".to_owned()])
        );
        let fine = write("fine", r#"{"services": {"app": {"labels": {"ulb.zone": "n"}}}}"#);
        assert_eq!(run(&[fine]), Ok(()));
        let broken = write("broken", "not json");
        assert!(run(std::slice::from_ref(&broken)).unwrap_err()[0].starts_with(&broken));
        assert_eq!(run(&[]).unwrap_err(), vec![format!("usage: cargo xtask compose-zones {USAGE}")]);
    }
}
