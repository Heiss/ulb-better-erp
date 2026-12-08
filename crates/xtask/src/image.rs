//! `cargo xtask image-check <inspect.json> [budgets.json]`: the container
//! image keeps the promises of `okf/ops/docker.md` (DEP-03, DEP-04): the
//! own CLI as entry point with `serve` as default, a health check through
//! the CLI, a non-root user, and a size that does not grow past its budget.

use serde_json::Value;

/// User and group the image runs as (`nonroot` of distroless images).
pub const USER: &str = "65532:65532";

/// The image size budget in bytes, from `budgets.json` (`image_bytes`).
///
/// # Errors
///
/// Fails when the key is missing or not a positive whole number.
pub fn budget(budgets: &Value) -> Result<u64, String> {
    budgets
        .get("image_bytes")
        .and_then(Value::as_u64)
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| "budgets.json: `image_bytes` must be a positive whole number".to_owned())
}

fn strings(value: Option<&Value>) -> Vec<&str> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Findings for one image, from the first element of
/// `docker image inspect` output.
#[must_use]
pub fn check(inspect: &Value, budget_bytes: u64) -> Vec<String> {
    let image = inspect.get(0).unwrap_or(inspect);
    let config = image.get("Config");
    let field = |name: &str| config.and_then(|config| config.get(name));
    let mut problems = Vec::new();
    match image.get("Size").and_then(Value::as_u64) {
        Some(size) if size > budget_bytes => problems.push(format!(
            "image is {size} bytes, budget {budget_bytes}; make it smaller or raise `image_bytes` with owner-review"
        )),
        Some(_) => {}
        None => problems.push("inspect output has no `Size`".to_owned()),
    }
    let user = field("User").and_then(Value::as_str).unwrap_or_default();
    if user != USER {
        problems.push(format!("user is `{user}`, expected `{USER}` (no root)"));
    }
    if strings(field("Entrypoint")) != ["/ulb"] {
        problems.push("entrypoint must be [\"/ulb\"], the own CLI".to_owned());
    }
    if strings(field("Cmd")) != ["serve"] {
        problems.push("default command must be [\"serve\"]".to_owned());
    }
    let health = field("Healthcheck").and_then(|health| health.get("Test"));
    if strings(health) != ["CMD", "/ulb", "healthcheck"] {
        problems.push("health check must be [\"CMD\", \"/ulb\", \"healthcheck\"] (no shell in the image)".to_owned());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn good() -> Value {
        json!([{
            "Size": 1000,
            "Config": {
                "User": "65532:65532",
                "Entrypoint": ["/ulb"],
                "Cmd": ["serve"],
                "Healthcheck": { "Test": ["CMD", "/ulb", "healthcheck"] }
            }
        }])
    }

    #[test]
    fn a_good_image_at_its_budget_passes() {
        assert_eq!(check(&good(), 1000), Vec::<String>::new());
    }

    #[test]
    fn one_byte_over_the_budget_fails() {
        let problems = check(&good(), 999);
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].starts_with("image is 1000 bytes, budget 999"),
            "{problems:?}"
        );
    }

    #[test]
    fn missing_size_fails() {
        let mut image = good();
        image[0].as_object_mut().map(|object| object.remove("Size"));
        assert_eq!(check(&image, 1000), vec!["inspect output has no `Size`".to_owned()]);
    }

    #[test]
    fn root_or_missing_user_fails() {
        for user in [json!("0:0"), json!(""), Value::Null] {
            let mut image = good();
            image[0]["Config"]["User"] = user;
            assert_eq!(check(&image, 1000).len(), 1);
        }
    }

    #[test]
    fn entrypoint_command_and_health_check_are_fixed() {
        for (key, value) in [
            ("Entrypoint", json!(["/bin/sh", "-c"])),
            ("Entrypoint", Value::Null),
            ("Cmd", json!(["serve", "--x"])),
            ("Cmd", json!(["migrate"])),
            ("Healthcheck", json!({ "Test": ["CMD-SHELL", "curl -f localhost"] })),
            ("Healthcheck", Value::Null),
        ] {
            let mut image = good();
            image[0]["Config"][key] = value;
            assert_eq!(check(&image, 1000).len(), 1, "{key}");
        }
    }

    #[test]
    fn all_findings_are_reported_together() {
        let image = json!({ "Size": 5, "Config": {} });
        assert_eq!(check(&image, 1).len(), 5);
    }

    #[test]
    fn budget_needs_a_positive_number() {
        assert_eq!(budget(&json!({ "image_bytes": 7 })), Ok(7));
        for bad in [json!({}), json!({ "image_bytes": 0 }), json!({ "image_bytes": "7" })] {
            assert!(budget(&bad).is_err(), "{bad}");
        }
    }
}
