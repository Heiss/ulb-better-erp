//! `cargo xtask compose-secrets`: every secret a Compose service reads from
//! the volume of `secrets:init` exists, and every `NAME_FILE` the app image
//! gets is one the binary resolves (#277). A file nobody writes stops a
//! service at its start; a `NAME_FILE` the binary does not resolve leaves
//! `NAME` empty without a word (the live server's key, for example).

use serde_json::Value;
use ulb_core::env_files::{FILE_SUFFIX, SECRET_NAMES};
use ulb_core::secrets::FILES;

use crate::read_file;

pub const USAGE: &str = "<config.json>";

/// The directory `secrets:init` writes to, as Compose mounts it.
const DIR: &str = "/run/ulb-secrets/";

pub fn run(args: &[String]) -> Result<(), Vec<String>> {
    let path = args
        .first()
        .ok_or_else(|| vec![format!("usage: cargo xtask compose-secrets {USAGE}")])?;
    let config: Value = serde_json::from_str(&read_file(path)?).map_err(|error| vec![format!("{path}: {error}")])?;
    let problems = check(&config);
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

/// Every string anywhere in `value`.
fn strings<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => out.push(text),
        Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
        Value::Object(map) => map.values().for_each(|item| strings(item, out)),
        _ => {}
    }
}

/// The secret files a text names: each `/run/ulb-secrets/<name>`.
fn named_files(text: &str) -> Vec<&str> {
    text.match_indices(DIR)
        .map(|(start, _)| {
            let rest = &text[start + DIR.len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.'))
                .unwrap_or(rest.len());
            &rest[..end]
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The problems of a `docker compose config --format json` document.
#[must_use]
pub fn check(config: &Value) -> Vec<String> {
    let Some(services) = config.get("services").and_then(Value::as_object) else {
        return vec!["no services in the configuration".to_owned()];
    };
    let mut problems = Vec::new();
    for (name, service) in services {
        // `secrets:init` itself writes the directory; it names no file.
        let mut texts = Vec::new();
        strings(service, &mut texts);
        let mut unknown: Vec<&str> = texts
            .iter()
            .flat_map(|text| named_files(text))
            .filter(|file| !FILES.contains(file))
            .collect();
        unknown.sort_unstable();
        unknown.dedup();
        problems.extend(
            unknown
                .into_iter()
                .map(|file| format!("service `{name}` reads `{DIR}{file}`, which `secrets:init` does not write")),
        );
        // Only the app image resolves `NAME_FILE` itself; it is the one built here.
        if service.get("build").is_none() {
            continue;
        }
        let Some(environment) = service.get("environment").and_then(Value::as_object) else {
            continue;
        };
        for (variable, value) in environment {
            let Some(setting) = variable.strip_suffix(FILE_SUFFIX) else {
                continue;
            };
            let in_volume = value.as_str().is_some_and(|path| path.starts_with(DIR));
            if in_volume && !SECRET_NAMES.contains(&setting) {
                problems.push(format!(
                    "service `{name}` sets `{variable}`, but the binary resolves no `{setting}` from a file (ulb_core::env_files::SECRET_NAMES)"
                ));
            }
        }
    }
    // The same order whether serde_json keeps the document's order or not.
    problems.sort();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("xtask-secrets-{name}-{}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn known_files_and_resolved_settings_pass() {
        let config = json!({ "services": {
            "app": { "build": {}, "environment": {
                "APP_KEY_FILE": "/run/ulb-secrets/app_key",
                "REVERB_APP_SECRET_FILE": "/run/ulb-secrets/live_app_secret",
                // A host secret the app reads itself, outside the volume.
                "ZONE_N_API_TOKEN_FILE": "/run/secrets/n_api_token",
                "LOG_LEVEL": "info"
            } },
            "redis": { "command": ["sh", "-c", "cat /run/ulb-secrets/redis_password | x"] },
            "secrets": { "volumes": [{ "target": "/run/ulb-secrets" }] }
        } });
        assert_eq!(check(&config), Vec::<String>::new());
    }

    #[test]
    fn a_file_nobody_writes_fails_wherever_it_is_named() {
        let config = json!({ "services": {
            "live": { "entrypoint": ["sh", "-c", "K=\"$(cat /run/ulb-secrets/live_key)\" exec x"] },
            "db": { "environment": { "POSTGRES_PASSWORD_FILE": "/run/ulb-secrets/db_pass" } }
        } });
        assert_eq!(
            check(&config),
            vec![
                "service `db` reads `/run/ulb-secrets/db_pass`, which `secrets:init` does not write",
                "service `live` reads `/run/ulb-secrets/live_key`, which `secrets:init` does not write",
            ]
        );
    }

    #[test]
    fn a_setting_the_binary_does_not_resolve_fails_only_for_the_app_image() {
        let config = json!({ "services": {
            "app": { "build": {}, "environment": { "REVERB_HOST_FILE": "/run/ulb-secrets/app_key" } },
            "db": { "environment": { "POSTGRES_PASSWORD_FILE": "/run/ulb-secrets/db_password" } }
        } });
        assert_eq!(
            check(&config),
            vec![
                "service `app` sets `REVERB_HOST_FILE`, but the binary resolves no `REVERB_HOST` from a file (ulb_core::env_files::SECRET_NAMES)"
            ]
        );
    }

    #[test]
    fn findings_and_bad_input_fail() {
        let bad = write("bad", r#"{"services": {"x": {"command": "/run/ulb-secrets/nope"}}}"#);
        assert_eq!(run(std::slice::from_ref(&bad)).unwrap_err().len(), 1);
        let fine = write("fine", r#"{"services": {"x": {}}}"#);
        assert_eq!(run(&[fine]), Ok(()));
        let broken = write("broken", "not json");
        assert!(run(std::slice::from_ref(&broken)).unwrap_err()[0].starts_with(&broken));
        assert_eq!(run(&[]).unwrap_err(), vec![format!("usage: cargo xtask compose-secrets {USAGE}")]);
        assert_eq!(check(&json!({})), vec!["no services in the configuration"]);
    }
}
