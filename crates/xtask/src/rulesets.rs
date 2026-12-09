//! Checks of the ruleset import files in `.github/rulesets/`
//! (`okf/ops/rulesets.md`): the owner imports them by hand, so a broken
//! file or a bypass on `main` must fail before it reaches him.

use serde_json::Value;

/// Stands for the numeric ID of the release app until the owner imports
/// the file; the app ID is not readable for Claude.
pub const APP_PLACEHOLDER: &str = "REPLACE_WITH_RELEASE_APP_ID";

/// Findings of one ruleset file, and whether it still holds the
/// placeholder of the app ID (a warning, not a finding).
#[must_use]
pub fn check(name: &str, ruleset: &Value) -> (Vec<String>, bool) {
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
        match actor.get("actor_id") {
            Some(Value::String(id)) if id == APP_PLACEHOLDER => placeholder = true,
            Some(Value::Number(id)) if id.as_u64().is_some() => {}
            other => problems.push(format!(
                "{name}: bypass actor_id {other:?} is neither a number nor the placeholder"
            )),
        }
    }
    (problems, placeholder)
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
        assert_eq!(check("t.json", &ruleset("~ALL", &app)), (vec![], false));
        assert_eq!(
            check("m.json", &ruleset("~DEFAULT_BRANCH", &json!([]))),
            (vec![], false)
        );
    }

    #[test]
    fn the_placeholder_is_reported_but_not_a_finding() {
        let app = json!([{ "actor_id": APP_PLACEHOLDER, "actor_type": "Integration" }, { "actor_id": 5 }]);
        assert_eq!(check("t.json", &ruleset("~ALL", &app)), (vec![], true));
    }

    #[test]
    fn main_with_a_bypass_fails() {
        for include in ["~DEFAULT_BRANCH", "refs/heads/main"] {
            let (problems, _) = check("m.json", &ruleset(include, &json!([{ "actor_id": 1 }])));
            assert_eq!(problems, vec!["m.json: `main` keeps no bypass actor".to_owned()]);
        }
    }

    #[test]
    fn other_actor_ids_fail() {
        for id in [json!("123"), json!(-1), Value::Null] {
            let (problems, placeholder) = check("t.json", &ruleset("~ALL", &json!([{ "actor_id": id }])));
            assert_eq!(problems.len(), 1, "{id}");
            assert!(!placeholder);
        }
    }

    #[test]
    fn missing_fields_fail() {
        let (problems, _) = check("e.json", &json!({ "name": "", "rules": [] }));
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
