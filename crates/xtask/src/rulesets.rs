//! Checks of the ruleset import files in `.github/rulesets/`
//! (`okf/ops/rulesets.md`): the owner imports them by hand, so a broken
//! file or a bypass on `main` must fail before it reaches him.

use serde_json::Value;

/// Stands for the numeric ID of the release app in a checkout without the
/// variable `RELEASE_APP_ID`; CI checks the files against that variable.
pub const APP_PLACEHOLDER: &str = "REPLACE_WITH_RELEASE_APP_ID";

/// Findings of one ruleset file, and whether it still holds the
/// placeholder of the app ID (a warning, not a finding). With `app`, the
/// ID of the release app, every `Integration` bypass actor must be that app.
#[must_use]
pub fn check(name: &str, ruleset: &Value, app: Option<u64>) -> (Vec<String>, bool) {
    let mut problems = Vec::new();
    for key in ["name", "target", "enforcement"] {
        if ruleset.get(key).and_then(Value::as_str).is_none_or(str::is_empty) {
            problems.push(format!("{name}: `{key}` is missing"));
        }
    }
    if ruleset.get("rules").and_then(Value::as_array).is_none_or(Vec::is_empty) {
        problems.push(format!("{name}: no `rules`"));
    }
    let actors = ruleset
        .get("bypass_actors")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let includes = ruleset
        .pointer("/conditions/ref_name/include")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let main = includes
        .iter()
        .filter_map(Value::as_str)
        .any(|pattern| pattern == "~DEFAULT_BRANCH" || pattern == "refs/heads/main");
    if main && !actors.is_empty() {
        problems.push(format!("{name}: `main` keeps no bypass actor"));
    }
    let mut placeholder = false;
    for actor in actors {
        match check_actor(name, actor, app) {
            Ok(found) => placeholder |= found,
            Err(problem) => problems.push(problem),
        }
    }
    (problems, placeholder)
}

/// One bypass actor: `Ok(true)` for the placeholder without `app`.
fn check_actor(name: &str, actor: &Value, app: Option<u64>) -> Result<bool, String> {
    let integration = actor.get("actor_type").and_then(Value::as_str) == Some("Integration");
    match (actor.get("actor_id"), app) {
        (Some(Value::String(id)), None) if id == APP_PLACEHOLDER => Ok(true),
        (Some(Value::String(id)), Some(app)) if id == APP_PLACEHOLDER => Err(format!(
            "{name}: replace {APP_PLACEHOLDER} with the release app ID {app}"
        )),
        (Some(Value::Number(id)), Some(app)) if integration && id.as_u64() != Some(app) => {
            Err(format!("{name}: app {id} is not the release app {app}"))
        }
        (Some(Value::Number(id)), _) if id.as_u64().is_some() => Ok(false),
        (other, _) => Err(format!(
            "{name}: bypass actor_id {other:?} is neither a number nor the placeholder"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ruleset(include: &str, actors: &Value) -> Value {
        json!({
            "name": "x", "target": "branch", "enforcement": "active",
            "bypass_actors": actors,
            "conditions": { "ref_name": { "include": [include], "exclude": [] } },
            "rules": [{ "type": "deletion" }]
        })
    }

    #[test]
    fn a_clean_ruleset_passes() {
        let app = json!([{ "actor_id": 123, "actor_type": "Integration", "bypass_mode": "always" }]);
        assert_eq!(check("t.json", &ruleset("~ALL", &app), None), (vec![], false));
        assert_eq!(check("t.json", &ruleset("~ALL", &app), Some(123)), (vec![], false));
        assert_eq!(
            check("m.json", &ruleset("~DEFAULT_BRANCH", &json!([])), Some(1)),
            (vec![], false)
        );
    }

    #[test]
    fn the_placeholder_is_reported_but_not_a_finding() {
        let app = json!([{ "actor_id": APP_PLACEHOLDER, "actor_type": "Integration" }, { "actor_id": 5 }]);
        assert_eq!(check("t.json", &ruleset("~ALL", &app), None), (vec![], true));
    }

    #[test]
    fn with_the_app_id_the_placeholder_and_other_apps_fail() {
        let app = json!([{ "actor_id": APP_PLACEHOLDER, "actor_type": "Integration" }, { "actor_id": 5, "actor_type": "RepositoryRole" }]);
        assert_eq!(
            check("t.json", &ruleset("~ALL", &app), Some(42)),
            (
                vec![format!("t.json: replace {APP_PLACEHOLDER} with the release app ID 42")],
                false
            )
        );
        let other = json!([{ "actor_id": 7, "actor_type": "Integration" }]);
        assert_eq!(
            check("t.json", &ruleset("~ALL", &other), Some(42)),
            (vec!["t.json: app 7 is not the release app 42".to_owned()], false)
        );
    }

    #[test]
    fn main_with_a_bypass_fails() {
        for include in ["~DEFAULT_BRANCH", "refs/heads/main"] {
            let (problems, _) = check("m.json", &ruleset(include, &json!([{ "actor_id": 1 }])), None);
            assert_eq!(problems, vec!["m.json: `main` keeps no bypass actor".to_owned()]);
        }
    }

    #[test]
    fn other_actor_ids_fail() {
        for app in [None, Some(1)] {
            for id in [json!("123"), json!(-1), Value::Null] {
                let (problems, placeholder) = check("t.json", &ruleset("~ALL", &json!([{ "actor_id": id }])), app);
                assert_eq!(problems.len(), 1, "{id}");
                assert!(
                    problems[0].contains("neither a number nor the placeholder"),
                    "{problems:?}"
                );
                assert!(!placeholder);
            }
        }
    }

    #[test]
    fn missing_fields_fail() {
        let (problems, _) = check("e.json", &json!({ "name": "", "rules": [] }), None);
        assert_eq!(
            problems,
            vec![
                "e.json: `name` is missing".to_owned(),
                "e.json: `target` is missing".to_owned(),
                "e.json: `enforcement` is missing".to_owned(),
                "e.json: no `rules`".to_owned(),
            ]
        );
    }
}
