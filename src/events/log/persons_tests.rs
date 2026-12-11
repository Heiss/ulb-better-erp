//! Pure rules of person fields (#208): which names are persons, which
//! values a person field may hold, and that no person the viewer may not
//! see leaves [`shown`], whatever shape the value has.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use ulb_core::events::REDACTED;

use super::{HIDDEN, PersonFieldError, Sight, check, hide_side, looks_like_person, shown};

#[test]
fn names_of_persons_are_recognised_in_every_spelling() {
    for field in [
        "assignee",
        "assignees",
        "assignee_id",
        "reviewer_ids",
        "created_by",
        "assignedTo",
        "ownerId",
        "requester",
        "team-members",
        "author.name",
        "responsible",
        "Watcher",
        "user",
        "account_id",
        "worker",
    ] {
        assert!(looks_like_person(field), "{field}");
    }
    for field in [
        "name",
        "title",
        "status",
        "class",
        "v4_flag",
        "step",
        "byte_count",
        "usage",
        "",
        "__",
    ] {
        assert!(!looks_like_person(field), "{field}");
    }
}

#[test]
fn an_undeclared_person_field_is_refused() {
    let error = check("ZZNONE", [None, Some(&json!({ "title": "x", "assignee": 4 }))]);
    assert_eq!(
        error,
        Err(PersonFieldError::Undeclared {
            prefix: "ZZNONE".to_owned(),
            field: "assignee".to_owned()
        })
    );
    assert_eq!(
        check("ZZNONE", [Some(&json!({ "title": "x" })), Some(&json!([1, 2]))]),
        Ok(())
    );
    assert_eq!(check("ZZNONE", [None, None]), Ok(()));
}

/// Every shape a value can have, nested two levels, with account IDs and
/// names in it.
fn shapes() -> Vec<Value> {
    let leaves = vec![
        Value::Null,
        json!(7),
        json!(0),
        json!(-3),
        json!(2.5),
        json!(true),
        json!("Anna"),
        json!(REDACTED),
        json!({ "id": 7, "name": "Anna" }),
    ];
    let mut values = leaves.clone();
    values.push(Value::Array(leaves.clone()));
    values.push(json!([[7, "Anna"], { "list": [7] }]));
    values.push(json!([]));
    values
}

/// Whether `value` still names a person: an account ID or a name other
/// than [`HIDDEN`] and [`REDACTED`], at any depth.
fn names_someone(value: &Value) -> bool {
    match value {
        Value::Number(_) => true,
        Value::String(text) => text != HIDDEN && text != REDACTED,
        Value::Array(items) => items.iter().any(names_someone),
        Value::Object(fields) => fields.values().any(names_someone),
        Value::Null | Value::Bool(_) => false,
    }
}

/// The class of #208: whatever a person field holds, a viewer who sees
/// nobody learns nobody from it.
#[test]
fn a_viewer_who_sees_nobody_learns_nobody_from_any_value() {
    let blind = Sight::default();
    for value in shapes() {
        let result = shown(&value, "platform", &blind);
        assert!(!names_someone(&result), "{value} became {result}");
    }
}

#[test]
fn a_viewer_sees_exactly_the_persons_they_may() {
    let sight = Sight {
        accounts: BTreeSet::from([7, 9]),
        links: BTreeMap::from([
            (("gitlab".to_owned(), "anna".to_owned()), 9),
            (("gitlab".to_owned(), "otto".to_owned()), 11),
        ]),
        names: false,
    };
    assert_eq!(shown(&json!(7), "platform", &sight), json!(7));
    assert_eq!(shown(&json!(8), "platform", &sight), json!(HIDDEN));
    assert_eq!(
        shown(&json!([7, 8, null]), "platform", &sight),
        json!([7, HIDDEN, null])
    );
    // A linked name follows its account; an unlinked one the owning unit.
    assert_eq!(shown(&json!("anna"), "gitlab", &sight), json!("anna"));
    assert_eq!(shown(&json!("otto"), "gitlab", &sight), json!(HIDDEN));
    assert_eq!(shown(&json!("eve"), "gitlab", &sight), json!(HIDDEN));
    // The link belongs to its source: the same name elsewhere is unlinked.
    assert_eq!(shown(&json!("anna"), "jira", &sight), json!(HIDDEN));
    let names = Sight { names: true, ..sight };
    assert_eq!(shown(&json!("eve"), "gitlab", &names), json!("eve"));
    assert_eq!(shown(&json!("otto"), "gitlab", &names), json!(HIDDEN));
    assert_eq!(shown(&json!(REDACTED), "gitlab", &Sight::default()), json!(REDACTED));
    assert_eq!(shown(&json!({ "id": 7 }), "platform", &names), json!(HIDDEN));
}

#[test]
fn only_declared_fields_of_an_object_change() {
    let mut side = json!({ "title": "Fix", "assignee": 8, "reviewers": [8], "count": 8 });
    hide_side(
        &mut side,
        &["assignee", "reviewers", "missing"],
        "platform",
        &Sight::default(),
    );
    assert_eq!(
        side,
        json!({ "title": "Fix", "assignee": HIDDEN, "reviewers": [HIDDEN], "count": 8 })
    );
    let mut list = json!([8]);
    hide_side(&mut list, &["assignee"], "platform", &Sight::default());
    assert_eq!(list, json!([8]));
}
