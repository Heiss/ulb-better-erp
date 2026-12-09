use serde_json::json;

use super::*;

fn scenario(value: Value) -> Scenario {
    serde_json::from_value(value).expect("valid scenario")
}

fn plan(files: Vec<Value>) -> Result<Plan, String> {
    Plan::new(
        files
            .into_iter()
            .enumerate()
            .map(|(i, value)| (PathBuf::from(format!("f{i}.json")), scenario(value)))
            .collect(),
    )
}

fn vars(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

#[test]
fn defaults_make_a_short_step_a_get_expecting_200() {
    let step: Step = serde_json::from_value(json!({ "name": "home", "path": "/" })).expect("step");
    assert_eq!(
        (step.method.as_str(), step.weight, step.expect.as_slice()),
        ("GET", 1, &[200][..])
    );
    assert!(!step.writes());
    assert!(step.capture.is_empty() && step.headers.is_empty() && step.body.is_none());
}

#[test]
fn unknown_fields_are_refused() {
    let result: Result<Step, _> = serde_json::from_value(json!({ "name": "a", "path": "/", "wieght": 3 }));
    assert!(result.is_err());
}

#[test]
fn files_merge_and_steps_are_picked_by_weight() {
    let plan = plan(vec![
        json!({ "area": "core", "steps": [ { "name": "a", "path": "/a", "weight": 3 } ] }),
        json!({ "area": "board", "steps": [ { "name": "b", "path": "/b", "weight": 1 } ] }),
    ])
    .expect("valid plan");
    assert_eq!(
        plan.areas.iter().map(|(area, _)| area.as_str()).collect::<Vec<_>>(),
        ["board", "core"]
    );
    let mut rng = Rng::for_user(42, 1);
    let picks = (0..4000).filter(|_| plan.pick(&mut rng).name == "a").count();
    assert!((2800..3200).contains(&picks), "about three in four: {picks}");
}

#[test]
fn picking_is_exact_at_the_weight_boundaries() {
    let plan = plan(vec![json!({ "area": "core", "steps": [
        { "name": "a", "path": "/a", "weight": 1 },
        { "name": "b", "path": "/b", "weight": 2 },
    ] })])
    .expect("valid plan");
    assert_eq!(plan.cumulative, [1, 3]);
    // partition_point over the running sums: roll 0 -> a, rolls 1 and 2 -> b.
    let index = |roll: u64| plan.cumulative.partition_point(|&sum| sum <= roll);
    assert_eq!([index(0), index(1), index(2)], [0, 1, 1]);
}

#[test]
fn every_problem_is_listed() {
    let problems = plan(vec![
        json!({ "area": "core", "steps": [
            { "name": "Bad Name", "path": "x", "method": "FETCH", "weight": 0, "expect": [] },
            { "name": "dup", "path": "//evil" },
            { "name": "get-body", "path": "/", "body": {} },
            { "name": "cap", "path": "/", "capture": { "vu": "/id", "x": "id" } },
            { "name": "uses", "path": "/s/{space_id}", "method": "POST", "body": { "n": "{nothing}" } },
        ] }),
        json!({ "area": "core", "steps": [ { "name": "dup", "path": "/" } ] }),
        json!({ "area": "empty" }),
    ])
    .expect_err("invalid plan");
    for expected in [
        "step name `Bad Name`",
        "method `FETCH`",
        "the path starts with one `/`",
        "weight 0",
        "`expect` lists HTTP statuses",
        "step `dup` is named twice",
        "a GET has no body",
        "capture `vu` from `/id`",
        "capture `x` from `id`",
        "no step captures `{space_id}`",
        "no step captures `{nothing}`",
        "area `core` also in f0.json",
        "f2.json: no steps; give a `reason` why",
    ] {
        assert!(problems.contains(expected), "missing `{expected}` in:\n{problems}");
    }
}

#[test]
fn an_area_without_steps_needs_a_reason_and_a_plan_needs_steps() {
    let problems = plan(vec![json!({ "area": "telephony", "reason": "no HTTP routes yet" })]).expect_err("no steps");
    assert_eq!(problems, "no steps to run");
}

#[test]
fn captures_of_setup_steps_serve_later_steps() {
    let plan = plan(vec![json!({
        "area": "core",
        "setup": [ { "name": "first", "path": "/api/spaces", "capture": { "space_id": "/0/id" } } ],
        "steps": [ { "name": "show", "path": "/spaces/{space_id}?by={vu}-{iter}-{run}" } ],
    })])
    .expect("valid plan");
    assert_eq!(plan.setup.len(), 1);
    assert_eq!(
        variables_of(&plan.steps[0]).into_iter().collect::<Vec<_>>(),
        ["iter", "run", "space_id", "vu"]
    );
}

#[test]
fn fill_replaces_variables_and_names_a_missing_one() {
    let values = vars(&[("vu", "7"), ("iter", "3")]);
    assert_eq!(fill("/a/{vu}/b-{iter}", &values).as_deref(), Ok("/a/7/b-3"));
    assert_eq!(fill("/no/variables", &values).as_deref(), Ok("/no/variables"));
    assert_eq!(fill("/open/{brace", &values).as_deref(), Ok("/open/{brace"));
    assert_eq!(fill("/{space_id}", &values), Err("space_id".to_owned()));
    let body = json!({ "name": "Last {vu}", "list": ["{iter}", 5, true, null] });
    assert_eq!(
        fill_json(&body, &values),
        Ok(json!({ "name": "Last 7", "list": ["3", 5, true, null] }))
    );
    assert_eq!(fill_json(&json!(["{x}"]), &values), Err("x".to_owned()));
    assert_eq!(fill_json(&json!({ "a": "{x}" }), &values), Err("x".to_owned()));
}

#[test]
fn capture_reads_strings_numbers_and_booleans() {
    let answer = json!([ { "id": 12, "name": "Raum", "open": true, "tags": [] } ]);
    assert_eq!(capture(&answer, "/0/id").as_deref(), Some("12"));
    assert_eq!(capture(&answer, "/0/name").as_deref(), Some("Raum"));
    assert_eq!(capture(&answer, "/0/open").as_deref(), Some("true"));
    assert_eq!(capture(&answer, "/0/tags"), None);
    assert_eq!(capture(&answer, "/1/id"), None);
    assert_eq!(capture(&json!({ "a": { "b": 1 } }), "/a/b").as_deref(), Some("1"));
}

#[test]
fn capture_selects_an_array_item_by_a_field() {
    let answer =
        json!([ { "id": 3, "name": "Raum A" }, { "id": 9, "name": "Lasttest" }, { "id": 4, "name": "Lasttest" } ]);
    assert_eq!(
        capture(&answer, "/[name=Lasttest]/id").as_deref(),
        Some("9"),
        "the first match"
    );
    assert_eq!(
        capture(&answer, "/[id=3]/name").as_deref(),
        Some("Raum A"),
        "numbers compare as text"
    );
    assert_eq!(capture(&answer, "/[name=Nichts]/id"), None);
    assert_eq!(capture(&answer, "/[name]/id"), None, "a selector needs `=`");
    assert_eq!(
        capture(&json!({ "name": "x" }), "/[name=x]"),
        None,
        "only arrays are searched"
    );
}

#[test]
fn files_are_found_in_the_tool_and_in_every_bundle() {
    let root = std::env::temp_dir().join(format!("ulb-load-scenarios-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let core = root.join("crates/loadtest/scenarios");
    let bundle = root.join("crates/bundles/board");
    let plain = root.join("crates/bundles/notes");
    for dir in [&core, &bundle, &plain] {
        std::fs::create_dir_all(dir).expect("dir");
    }
    std::fs::write(
        core.join("core.json"),
        r#"{"area":"core","steps":[{"name":"a","path":"/"}]}"#,
    )
    .expect("write");
    std::fs::write(core.join("README.md"), "not a scenario").expect("write");
    std::fs::write(bundle.join("load.json"), r#"{"area":"board","reason":"later"}"#).expect("write");
    std::fs::write(bundle.join("Cargo.toml"), "").expect("write");
    std::fs::write(plain.join("Cargo.toml"), "").expect("write");

    let found = load(&root).expect("readable");
    let areas: Vec<&str> = found.iter().map(|(_, s)| s.area.as_str()).collect();
    assert_eq!(areas, ["board", "core"]);
    assert_eq!(bundle_crates(&root).expect("readable"), [bundle.clone(), plain]);

    std::fs::write(bundle.join("load.json"), "{").expect("write");
    assert!(load(&root).expect_err("broken").contains("board/load.json"));
    std::fs::remove_dir_all(&root).expect("clean up");
    assert!(load(&root).expect("missing dirs are empty").is_empty());
}
