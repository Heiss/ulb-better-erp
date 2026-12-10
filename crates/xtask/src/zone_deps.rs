//! `cargo xtask zone-deps`: the build of zone N contains no crate of zone V3
//! (SEC-02, `okf/architecture/zones.md`, design point 2).
//!
//! A crate of zone V3 says so in its manifest:
//!
//! ```toml
//! [package.metadata.ulb]
//! zone = "v3"
//! ```
//!
//! The application reaches it only as an optional dependency that its
//! feature `zone-v3` enables. The check reads `cargo metadata` resolved with
//! the default features (the N build) and walks the normal dependencies of
//! the application; build and dev dependencies do not end up in the binary.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde_json::Value;

/// The application package, the root of the N build.
pub const ROOT: &str = "ulb-better-erp";

/// The feature that makes the V3 build.
pub const FEATURE: &str = "zone-v3";

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The packages of the metadata: names by ID, the IDs marked `zone = "v3"`,
/// the application's ID, and problems with unknown zone values.
struct Packages<'a> {
    names: BTreeMap<&'a str, &'a str>,
    v3: BTreeSet<&'a str>,
    root: Option<&'a str>,
    problems: Vec<String>,
}

fn packages(metadata: &Value) -> Packages<'_> {
    let mut found = Packages {
        names: BTreeMap::new(),
        v3: BTreeSet::new(),
        root: None,
        problems: Vec::new(),
    };
    for package in list(metadata, "packages") {
        let (id, name) = (text(package, "id"), text(package, "name"));
        found.names.insert(id, name);
        if name == ROOT {
            found.root = Some(id);
        }
        match package.pointer("/metadata/ulb/zone").map(Value::as_str) {
            None | Some(Some("n")) => {}
            Some(Some("v3")) => {
                found.v3.insert(id);
            }
            Some(other) => found.problems.push(format!(
                "{name}: [package.metadata.ulb] zone = {} is neither \"n\" nor \"v3\"",
                other.map_or_else(|| "(not text)".to_owned(), |zone| format!("{zone:?}"))
            )),
        }
    }
    found
}

/// The V3 crates reachable from `root` over normal dependencies, each with
/// the way from the application, breadth first.
fn reachable_v3<'a>(nodes: &BTreeMap<&'a str, &'a Value>, root: &'a str, v3: &BTreeSet<&str>) -> Vec<Vec<&'a str>> {
    let mut parent: BTreeMap<&str, &str> = BTreeMap::new();
    let mut queue = VecDeque::from([root]);
    let mut seen = BTreeSet::from([root]);
    let mut ways = Vec::new();
    while let Some(id) = queue.pop_front() {
        if v3.contains(id) {
            let mut way = vec![id];
            while let Some(previous) = parent.get(way[way.len() - 1]) {
                way.push(previous);
            }
            way.reverse();
            ways.push(way);
            continue;
        }
        let Some(node) = nodes.get(id) else { continue };
        for dep in list(node, "deps") {
            let normal = list(dep, "dep_kinds")
                .iter()
                .any(|kind| kind.get("kind").is_none_or(Value::is_null));
            // Two checks, not one condition: a crate seen before must never
            // get a second parent, or the way back would run in a circle.
            if !normal {
                continue;
            }
            let pkg = text(dep, "pkg");
            if seen.insert(pkg) {
                parent.insert(pkg, id);
                queue.push_back(pkg);
            }
        }
    }
    ways
}

/// Problems in `cargo metadata --format-version 1` output resolved without
/// extra features: a V3 crate the application reaches, the feature
/// `zone-v3` switched on, an unknown zone value, or no application.
#[must_use]
pub fn check(metadata: &Value) -> Vec<String> {
    let Packages {
        names,
        v3,
        root,
        mut problems,
    } = packages(metadata);
    let Some(root) = root else {
        problems.push(format!("package `{ROOT}` not found in the metadata"));
        return problems;
    };
    let nodes: BTreeMap<&str, &Value> = list(metadata.get("resolve").unwrap_or(&Value::Null), "nodes")
        .iter()
        .map(|node| (text(node, "id"), node))
        .collect();
    let feature_on = nodes.get(root).is_some_and(|node| {
        list(node, "features")
            .iter()
            .any(|feature| feature.as_str() == Some(FEATURE))
    });
    if feature_on {
        problems.push(format!(
            "the N build has the feature `{FEATURE}` on: a crate of the workspace enables `{ROOT}/{FEATURE}`"
        ));
    }
    for way in reachable_v3(&nodes, root, &v3) {
        let way: Vec<&str> = way.iter().map(|id| names.get(id).copied().unwrap_or(id)).collect();
        problems.push(format!(
            "the N build contains the V3 crate `{}`: {}",
            way.last().copied().unwrap_or_default(),
            way.join(" -> ")
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::check;

    fn package(id: &str, zone: Option<Value>) -> Value {
        let metadata = zone.map_or(Value::Null, |zone| json!({ "ulb": { "zone": zone } }));
        json!({ "id": id, "name": id, "metadata": metadata })
    }

    fn dep(pkg: &str, kind: Option<&str>) -> Value {
        json!({ "pkg": pkg, "dep_kinds": [{ "kind": kind, "target": null }] })
    }

    fn metadata(packages: &[Value], nodes: Vec<(&str, Vec<Value>, Vec<&str>)>) -> Value {
        let nodes: Vec<Value> = nodes
            .into_iter()
            .map(|(id, deps, features)| json!({ "id": id, "deps": deps, "features": features }))
            .collect();
        json!({ "packages": packages, "resolve": { "nodes": nodes } })
    }

    fn workspace(root_deps: Vec<Value>, root_features: Vec<&str>) -> Value {
        metadata(
            &[
                package("ulb-better-erp", None),
                package("ulb-core", None),
                package("ulb-bundle-wiki", Some(json!("n"))),
                package("ulb-bundle-personnel", Some(json!("v3"))),
                package("serde", None),
            ],
            vec![
                ("ulb-better-erp", root_deps, root_features),
                ("ulb-core", vec![dep("serde", None)], vec![]),
                ("ulb-bundle-wiki", vec![dep("ulb-core", None)], vec![]),
                ("ulb-bundle-personnel", vec![dep("ulb-core", None)], vec![]),
                ("serde", vec![], vec![]),
            ],
        )
    }

    #[test]
    fn an_n_build_without_v3_crates_passes() {
        let deps = vec![dep("ulb-core", None), dep("ulb-bundle-wiki", None)];
        assert_eq!(check(&workspace(deps, vec!["default"])), Vec::<String>::new());
    }

    #[test]
    fn a_v3_crate_reached_directly_or_through_another_crate_fails_with_the_way() {
        let direct = workspace(vec![dep("ulb-bundle-personnel", None)], vec![]);
        assert_eq!(
            check(&direct),
            ["the N build contains the V3 crate `ulb-bundle-personnel`: ulb-better-erp -> ulb-bundle-personnel"]
        );
        let mut through = workspace(vec![dep("ulb-bundle-wiki", None)], vec![]);
        through["resolve"]["nodes"][2]["deps"] = json!([dep("ulb-bundle-personnel", None)]);
        assert_eq!(
            check(&through),
            ["the N build contains the V3 crate `ulb-bundle-personnel`: \
                 ulb-better-erp -> ulb-bundle-wiki -> ulb-bundle-personnel"]
        );
    }

    #[test]
    fn dev_and_build_dependencies_do_not_count() {
        let deps = vec![
            dep("ulb-bundle-personnel", Some("dev")),
            dep("ulb-bundle-personnel", Some("build")),
        ];
        assert_eq!(check(&workspace(deps, vec![])), Vec::<String>::new());
        let mixed = vec![json!({ "pkg": "ulb-bundle-personnel", "dep_kinds": [{ "kind": "dev" }, { "kind": null }] })];
        assert_eq!(check(&workspace(mixed, vec![])).len(), 1);
        let unlabelled = vec![json!({ "pkg": "ulb-bundle-personnel", "dep_kinds": [{}] })];
        assert_eq!(check(&workspace(unlabelled, vec![])).len(), 1);
    }

    #[test]
    fn the_feature_switched_on_in_the_n_build_fails() {
        assert_eq!(
            check(&workspace(vec![], vec!["default", "zone-v3"])),
            ["the N build has the feature `zone-v3` on: a crate of the workspace enables `ulb-better-erp/zone-v3`"]
        );
    }

    #[test]
    fn an_unknown_zone_value_fails() {
        let mut bad = workspace(vec![], vec![]);
        bad["packages"][1] = package("ulb-core", Some(json!("V3")));
        bad["packages"][4] = package("serde", Some(json!(3)));
        assert_eq!(
            check(&bad),
            [
                "ulb-core: [package.metadata.ulb] zone = \"V3\" is neither \"n\" nor \"v3\"",
                "serde: [package.metadata.ulb] zone = (not text) is neither \"n\" nor \"v3\"",
            ]
        );
    }

    #[test]
    fn metadata_without_the_application_fails() {
        assert_eq!(
            check(&json!({ "packages": [], "resolve": null })),
            ["package `ulb-better-erp` not found in the metadata"]
        );
        let unresolved = json!({ "packages": [package("ulb-better-erp", None)] });
        assert_eq!(check(&unresolved), Vec::<String>::new());
    }

    #[test]
    fn a_dependency_cycle_ends() {
        let mut cyclic = workspace(vec![dep("ulb-core", None)], vec![]);
        cyclic["resolve"]["nodes"][4]["deps"] = json!([dep("ulb-core", None), dep("ulb-better-erp", None)]);
        assert_eq!(check(&cyclic), Vec::<String>::new());
    }
}
