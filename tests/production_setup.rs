//! The production setup's files agree with each other (#270): every
//! setting that `compose.production.yaml` requires is in
//! `production.env.example`, every setting of the template is used by a
//! Compose file, the template holds no secret values (secrets are files on
//! the host), and every variable of `deploy/Caddyfile` reaches the proxy.
//! The running setup (TLS, redirect, Secure cookie) is the CI step
//! "Production smoke".

use std::collections::BTreeSet;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The names that follow `open` in `text`, up to the first character that
/// cannot be part of a variable name.
fn names_after(text: &str, open: &str) -> BTreeSet<String> {
    text.split(open)
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// `KEY=value` lines of an env file, comments and blank lines skipped.
fn template_keys() -> Vec<(String, String)> {
    read("production.env.example")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (key, value) = line.split_once('=').unwrap_or_else(|| panic!("not KEY=value: {line}"));
            (key.to_owned(), value.to_owned())
        })
        .collect()
}

#[test]
fn every_required_production_setting_is_in_the_template() {
    let keys: BTreeSet<String> = template_keys().into_iter().map(|(key, _)| key).collect();
    let production = read("compose.production.yaml");
    let required: BTreeSet<String> = production
        .split("${")
        .skip(1)
        .filter_map(|rest| rest.split_once(":?").map(|(name, _)| name.to_owned()))
        .filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    assert!(required.contains("ULB_HOST"), "{required:?}");
    let missing: Vec<&String> = required.difference(&keys).collect();
    assert!(
        missing.is_empty(),
        "required by compose.production.yaml, missing in production.env.example: {missing:?}"
    );
}

#[test]
fn every_template_setting_is_used_by_compose() {
    let compose = format!("{}\n{}", read("compose.yaml"), read("compose.production.yaml"));
    let interpolated = names_after(&compose, "${");
    for (key, _) in template_keys() {
        let passed_through = compose.lines().any(|line| line.trim() == format!("{key}:"));
        assert!(
            interpolated.contains(&key) || passed_through,
            "production.env.example sets {key}, which no Compose file reads"
        );
    }
}

#[test]
fn the_template_names_secret_files_never_secret_values() {
    for (key, value) in template_keys() {
        // `_URL` settings name endpoints (OIDC_TOKEN_URL), not secrets.
        let secret = !key.ends_with("_URL")
            && ["SECRET", "PASSWORD", "TOKEN", "APP_KEY", "PRIVATE"]
                .iter()
                .any(|word| key.contains(word));
        if secret {
            assert!(
                key.ends_with("_PATH") || key.ends_with("_DIR"),
                "{key} holds a secret value; name a file with {key}_PATH instead"
            );
            assert!(
                value.starts_with("./") || value.starts_with('/'),
                "{key}={value} is no path"
            );
        }
    }
}

#[test]
fn every_caddyfile_variable_reaches_the_proxy() {
    let caddyfile = read("deploy/Caddyfile");
    let production = read("compose.production.yaml");
    let proxy = production
        .split("\n    proxy:\n")
        .nth(1)
        .expect("proxy service in compose.production.yaml");
    let environment = proxy.split("environment:").nth(1).expect("proxy environment");
    let block: String = environment
        .lines()
        .skip(1)
        .take_while(|line| line.starts_with("            "))
        .collect::<Vec<_>>()
        .join("\n");
    for name in names_after(&caddyfile, "{$") {
        assert!(
            block.contains(&format!("{name}:")),
            "deploy/Caddyfile reads {name}, which the proxy does not get"
        );
    }
}
