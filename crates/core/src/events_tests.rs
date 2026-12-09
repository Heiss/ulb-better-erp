use serde_json::json;

use super::*;

const NOW: i64 = 1_796_760_000_000;

fn event() -> NewEvent {
    NewEvent {
        artifact: "WI-405".parse().expect("valid ID"),
        actor: Actor::Account(7),
        action: "status.changed".to_owned(),
        source: PLATFORM.to_owned(),
        occurred_at_ms: None,
        external_id: None,
        before: Some(json!({"status": "open", "title": "A"})),
        after: Some(json!({"status": "done", "title": "A"})),
        scope: None,
    }
}

fn gitlab(at: i64) -> NewEvent {
    NewEvent {
        actor: Actor::External("jdoe".to_owned()),
        source: GITLAB.to_owned(),
        occurred_at_ms: Some(at),
        external_id: Some("gl-4711".to_owned()),
        ..event()
    }
}

#[test]
fn a_platform_event_records_who_what_when_before_and_after() {
    let checked = event().check(NOW).expect("valid event");
    assert_eq!(checked.artifact.to_string(), "WI-405");
    assert_eq!(checked.actor, Actor::Account(7));
    assert_eq!(checked.action, "status.changed");
    assert_eq!(checked.source, PLATFORM);
    assert_eq!(checked.occurred_at_ms, NOW);
    assert_eq!(checked.recorded_at_ms, NOW);
    assert_eq!(checked.before, Some(json!({"status": "open", "title": "A"})));
    assert_eq!(checked.after, Some(json!({"status": "done", "title": "A"})));
    assert_eq!(checked.fields, ["status"]);
}

#[test]
fn a_gitlab_event_keeps_the_time_stamp_of_gitlab() {
    let earlier = NOW - 90_000;
    let checked = gitlab(earlier).check(NOW).expect("valid event");
    assert_eq!(checked.occurred_at_ms, earlier);
    assert_eq!(checked.recorded_at_ms, NOW);
    assert_eq!(checked.actor, Actor::External("jdoe".to_owned()));
}

#[test]
fn an_external_time_stamp_may_drift_up_to_the_skew_but_not_beyond() {
    assert!(gitlab(NOW + MAX_SKEW_MS).check(NOW).is_ok());
    assert_eq!(gitlab(NOW + MAX_SKEW_MS + 1).check(NOW), Err(EventError::FromTheFuture));
    assert!(gitlab(i64::MIN).check(NOW).is_ok());
    assert!(
        gitlab(i64::MAX).check(i64::MAX).is_ok(),
        "no overflow at the end of time"
    );
}

#[test]
fn an_external_source_needs_its_time_stamp_and_the_platform_takes_none() {
    let missing = NewEvent {
        occurred_at_ms: None,
        ..gitlab(NOW)
    };
    assert_eq!(missing.check(NOW), Err(EventError::MissingTime("gitlab".to_owned())));
    let own = NewEvent {
        occurred_at_ms: Some(NOW - 1),
        ..event()
    };
    assert_eq!(own.check(NOW), Err(EventError::OwnTimeOnPlatform));
}

#[test]
fn an_external_actor_needs_an_external_source_and_a_clean_name() {
    let on_platform = NewEvent {
        actor: Actor::External("jdoe".to_owned()),
        ..event()
    };
    assert_eq!(on_platform.check(NOW), Err(EventError::ExternalActorOnPlatform));
    for name in [
        String::new(),
        " jdoe".to_owned(),
        "jdoe ".to_owned(),
        "j\ndoe".to_owned(),
        "x".repeat(256),
    ] {
        let event = NewEvent {
            actor: Actor::External(name.clone()),
            ..gitlab(NOW)
        };
        assert_eq!(event.check(NOW), Err(EventError::ActorName), "{name:?}");
    }
    for name in ["x".repeat(255), "ä".repeat(255), "Jane Doe".to_owned()] {
        let event = NewEvent {
            actor: Actor::External(name.clone()),
            ..gitlab(NOW)
        };
        assert!(event.check(NOW).is_ok(), "{name:?}");
    }
}

#[test]
fn accounts_and_the_system_may_act_from_any_source() {
    for actor in [Actor::Account(1), Actor::System] {
        assert!(
            NewEvent {
                actor: actor.clone(),
                ..event()
            }
            .check(NOW)
            .is_ok()
        );
        assert!(NewEvent { actor, ..gitlab(NOW) }.check(NOW).is_ok());
    }
}

#[test]
fn an_event_without_a_change_is_refused() {
    let same = NewEvent {
        after: Some(json!({"status": "open", "title": "A"})),
        ..event()
    };
    assert_eq!(same.check(NOW), Err(EventError::NoChange));
}

#[test]
fn creation_deletion_and_stateless_actions_are_events() {
    let created = NewEvent {
        action: "created".to_owned(),
        before: None,
        ..event()
    };
    let checked = created.check(NOW).expect("created");
    assert_eq!(checked.fields, Vec::<String>::new());
    let deleted = NewEvent {
        action: "deleted".to_owned(),
        after: None,
        ..event()
    };
    assert!(deleted.check(NOW).is_ok());
    let viewed = NewEvent {
        action: "exported".to_owned(),
        before: None,
        after: None,
        ..event()
    };
    assert!(viewed.check(NOW).is_ok());
}

#[test]
fn a_side_larger_than_the_limit_is_refused() {
    // `"` + text + `"` is the compact JSON of a string.
    let fits = Some(Value::String("x".repeat(MAX_STATE_BYTES - 2)));
    let too_large = Some(Value::String("x".repeat(MAX_STATE_BYTES - 1)));
    assert!(
        NewEvent {
            before: None,
            after: fits.clone(),
            ..event()
        }
        .check(NOW)
        .is_ok()
    );
    assert!(
        NewEvent {
            before: fits,
            after: None,
            ..event()
        }
        .check(NOW)
        .is_ok()
    );
    assert_eq!(
        NewEvent {
            before: None,
            after: too_large.clone(),
            ..event()
        }
        .check(NOW),
        Err(EventError::TooLarge)
    );
    assert_eq!(
        NewEvent {
            before: too_large,
            after: None,
            ..event()
        }
        .check(NOW),
        Err(EventError::TooLarge)
    );
}

#[test]
fn action_keys_are_dotted_lower_case_words() {
    for good in [
        "created",
        "status.changed",
        "a",
        "label_2.added",
        &"a".repeat(MAX_ACTION_LEN),
    ] {
        assert!(action_is_valid(good), "{good}");
    }
    for bad in [
        "",
        ".",
        "status.",
        ".status",
        "status..changed",
        "Status",
        "2fa",
        "status.2",
        "status-changed",
        "status changed",
        "ä",
        &"a".repeat(MAX_ACTION_LEN + 1),
    ] {
        assert!(!action_is_valid(bad), "{bad}");
    }
    let event = NewEvent {
        action: "Bad".to_owned(),
        ..event()
    };
    assert_eq!(event.check(NOW), Err(EventError::Action("Bad".to_owned())));
}

#[test]
fn source_keys_are_short_lower_case_words() {
    for good in [
        "gitlab",
        "platform",
        "mail",
        "ex",
        "exchange-2",
        &"a".repeat(MAX_SOURCE_LEN),
    ] {
        assert!(source_is_valid(good), "{good}");
    }
    for bad in [
        "",
        "g",
        "GitLab",
        "2x",
        "-x",
        "git lab",
        "git_lab",
        &"a".repeat(MAX_SOURCE_LEN + 1),
    ] {
        assert!(!source_is_valid(bad), "{bad}");
    }
    let event = NewEvent {
        source: "Git".to_owned(),
        ..gitlab(NOW)
    };
    assert_eq!(event.check(NOW), Err(EventError::Source("Git".to_owned())));
}

#[test]
fn changed_fields_names_every_differing_top_level_field_once() {
    let before = json!({"a": 1, "b": 2, "c": {"x": 1}, "gone": true});
    let after = json!({"a": 1, "b": 3, "c": {"x": 2}, "new": null});
    assert_eq!(changed_fields(Some(&before), Some(&after)), ["b", "c", "gone", "new"]);
    assert_eq!(changed_fields(Some(&before), Some(&before)), Vec::<String>::new());
    assert_eq!(changed_fields(None, Some(&after)), Vec::<String>::new());
    assert_eq!(changed_fields(Some(&before), None), Vec::<String>::new());
    assert_eq!(changed_fields(Some(&json!(1)), Some(&json!(2))), Vec::<String>::new());
}

#[test]
fn actor_columns_round_trip() {
    for actor in [Actor::Account(3), Actor::External("jdoe".to_owned()), Actor::System] {
        let (account, name) = actor.columns();
        assert_eq!(Actor::from_columns(account, name), actor);
    }
    assert_eq!(Actor::Account(3).columns(), (Some(3), None));
    assert_eq!(Actor::System.columns(), (None, None));
    assert_eq!(
        Actor::from_columns(Some(4), Some("x".to_owned())),
        Actor::Account(4),
        "an account wins over a name"
    );
}

#[test]
fn every_refusal_has_its_own_text() {
    let texts: Vec<String> = [
        EventError::Action("X".to_owned()),
        EventError::Source("X".to_owned()),
        EventError::ActorName,
        EventError::ExternalActorOnPlatform,
        EventError::NoChange,
        EventError::TooLarge,
        EventError::MissingTime("gitlab".to_owned()),
        EventError::OwnTimeOnPlatform,
        EventError::FromTheFuture,
        EventError::ExternalId,
        EventError::ExternalIdOnPlatform,
        EventError::Scope("X".to_owned()),
        EventError::ScopeChange,
        EventError::MovedWithoutEvent {
            current: "space:1".to_owned(),
            named: "space:2".to_owned(),
        },
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let mut distinct = texts.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), texts.len(), "{texts:?}");
    assert!(texts.iter().all(|text| text.len() > 10), "{texts:?}");
}

#[test]
fn an_external_id_is_kept_checked_and_only_for_external_sources() {
    let checked = gitlab(NOW).check(NOW).expect("valid event");
    assert_eq!(checked.external_id.as_deref(), Some("gl-4711"));
    assert!(
        NewEvent {
            external_id: None,
            ..gitlab(NOW)
        }
        .check(NOW)
        .is_ok()
    );
    assert!(
        NewEvent {
            external_id: Some("x".repeat(MAX_EXTERNAL_ID_LEN)),
            ..gitlab(NOW)
        }
        .check(NOW)
        .is_ok()
    );
    for bad in [
        String::new(),
        " 1".to_owned(),
        "x".repeat(MAX_EXTERNAL_ID_LEN + 1),
        "1\u{200B}".to_owned(),
    ] {
        assert_eq!(
            NewEvent {
                external_id: Some(bad.clone()),
                ..gitlab(NOW)
            }
            .check(NOW),
            Err(EventError::ExternalId),
            "{bad:?}"
        );
    }
    assert_eq!(
        NewEvent {
            external_id: Some("1".to_owned()),
            ..event()
        }
        .check(NOW),
        Err(EventError::ExternalIdOnPlatform)
    );
}

fn moved(from: &str, to: &str) -> NewEvent {
    NewEvent::scope_changed("WI-405".parse().expect("valid ID"), Actor::Account(7), from, to)
}

fn in_scope(scope: &str) -> NewEvent {
    NewEvent {
        scope: Some(scope.to_owned()),
        ..event()
    }
}

#[test]
fn a_move_records_the_old_and_the_new_scope_and_belongs_to_the_old() {
    let checked = moved("space:1", "space:2").check(NOW).expect("valid move");
    assert_eq!(checked.action, SCOPE_CHANGED);
    assert_eq!(checked.source, PLATFORM);
    assert_eq!(checked.occurred_at_ms, NOW);
    assert_eq!(checked.before, Some(json!({"scope": "space:1"})));
    assert_eq!(checked.after, Some(json!({"scope": "space:2"})));
    assert_eq!(checked.fields, ["scope"]);
    assert_eq!(checked.scope.as_deref(), Some("space:1"));
    assert_eq!(checked.scope_after(), Some("space:2"));
}

#[test]
fn an_ordinary_event_stays_in_its_scope() {
    let checked = in_scope("space:1").check(NOW).expect("valid event");
    assert_eq!(checked.scope.as_deref(), Some("space:1"));
    assert_eq!(checked.scope_after(), Some("space:1"));
    assert_eq!(event().check(NOW).expect("valid event").scope_after(), None);
}

#[test]
fn a_move_needs_two_different_valid_scopes_and_the_old_one_as_its_own() {
    assert_eq!(moved("space:1", "space:1").check(NOW), Err(EventError::ScopeChange));
    assert_eq!(moved("space:1", "Space:2").check(NOW), Err(EventError::ScopeChange));
    assert_eq!(
        moved("Space:1", "space:2").check(NOW),
        Err(EventError::Scope("Space:1".to_owned()))
    );
    let other_own = NewEvent {
        scope: Some("space:3".to_owned()),
        ..moved("space:1", "space:2")
    };
    assert_eq!(other_own.check(NOW), Err(EventError::ScopeChange));
    let no_own = NewEvent {
        scope: None,
        ..moved("space:1", "space:2")
    };
    assert_eq!(no_own.check(NOW), Err(EventError::ScopeChange));
    let same_value_twice = NewEvent {
        before: Some(json!({"scope": "space:1", "title": "A"})),
        after: Some(json!({"scope": "space:1", "title": "B"})),
        ..moved("space:1", "space:2")
    };
    assert_eq!(same_value_twice.check(NOW), Err(EventError::ScopeChange));
    for (before, after) in [
        (None, Some(json!({"scope": "space:2"}))),
        (Some(json!({"scope": "space:1"})), None),
        (Some(json!({"scope": 1})), Some(json!({"scope": "space:2"}))),
        (Some(json!({"scope": "space:1"})), Some(json!({"room": "space:2"}))),
        (Some(json!("space:1")), Some(json!({"scope": "space:2"}))),
    ] {
        let event = NewEvent {
            before: before.clone(),
            after: after.clone(),
            ..moved("space:1", "space:2")
        };
        assert_eq!(
            event.check(NOW),
            Err(EventError::ScopeChange),
            "{before:?} -> {after:?}"
        );
    }
    let with_more = NewEvent {
        before: Some(json!({"scope": "space:1", "class": "V2"})),
        after: Some(json!({"scope": "space:2", "class": "V1"})),
        ..moved("space:1", "space:2")
    };
    let checked = with_more.check(NOW).expect("a move may change more fields");
    assert_eq!(checked.fields, ["class", "scope"]);
}

#[test]
fn only_a_move_is_checked_as_a_move() {
    let ordinary = NewEvent {
        before: Some(json!({"scope": "space:1"})),
        after: Some(json!({"scope": "space:1", "title": "A"})),
        ..in_scope("space:9")
    };
    assert!(ordinary.check(NOW).is_ok());
}

#[test]
fn scope_keys_are_short_lower_case_words() {
    for valid in ["s", "space:12", "unit:4/v2", "a-b_c.d", &"s".repeat(MAX_SCOPE_LEN)] {
        assert!(scope_is_valid(valid), "{valid}");
        assert!(in_scope(valid).check(NOW).is_ok(), "{valid}");
    }
    for invalid in [
        "",
        "1space",
        ":space",
        "Space",
        "space 1",
        "space\u{200B}",
        "space;1",
        "spaceß",
        &"s".repeat(MAX_SCOPE_LEN + 1),
    ] {
        assert!(!scope_is_valid(invalid), "{invalid:?}");
        assert_eq!(in_scope(invalid).check(NOW), Err(EventError::Scope(invalid.to_owned())));
    }
}

#[test]
fn an_artifact_in_a_scope_takes_only_events_of_that_scope() {
    let here = in_scope("space:1").check(NOW).expect("valid");
    let there = in_scope("space:2").check(NOW).expect("valid");
    let none = event().check(NOW).expect("valid");
    assert_eq!(check_continuity(None, &here), Ok(()));
    assert_eq!(check_continuity(None, &none), Ok(()));
    assert_eq!(check_continuity(Some("space:1"), &here), Ok(()));
    assert_eq!(
        check_continuity(Some("space:1"), &there),
        Err(EventError::MovedWithoutEvent {
            current: "space:1".to_owned(),
            named: "space:2".to_owned(),
        })
    );
    assert_eq!(
        check_continuity(Some("space:1"), &none),
        Err(EventError::MovedWithoutEvent {
            current: "space:1".to_owned(),
            named: String::new(),
        })
    );
    let away = moved("space:1", "space:2").check(NOW).expect("valid");
    assert_eq!(check_continuity(Some("space:1"), &away), Ok(()));
    assert!(
        check_continuity(Some("space:2"), &away).is_err(),
        "a move starts where the artifact is"
    );
    assert_eq!(check_continuity(away.scope_after(), &there), Ok(()));
}

#[test]
fn values_show_only_to_viewers_of_the_scope_at_event_time() {
    let visible = vec!["space:1".to_owned(), "space:3".to_owned()];
    assert!(values_visible(true, Some("space:1"), &visible));
    assert!(values_visible(true, Some("space:3"), &visible));
    assert!(!values_visible(true, Some("space:2"), &visible));
    assert!(!values_visible(true, Some("space:1"), &[]));
    assert!(!values_visible(true, None, &visible), "a scoped type fails closed");
    assert!(values_visible(false, None, &[]), "a type without scopes");
    assert!(!values_visible(false, Some("space:1"), &visible), "fails closed");
}

#[test]
fn the_lock_key_is_fnv_1a_of_the_id() {
    let key = |id: &str| lock_key(&id.parse().expect("valid ID"));
    // FNV-1a 32 of "WI-1" and "WI-2", computed independently.
    assert_eq!(key("WI-1"), i32::from_ne_bytes(0x9263_ddc3u32.to_ne_bytes()));
    assert_eq!(key("WI-1"), key("WI-1"));
    assert_ne!(key("WI-1"), key("WI-2"));
    assert_ne!(key("WI-1"), key("WO-1"));
    assert_eq!(LOCK_CLASS, 148);
}

#[test]
fn a_link_needs_an_external_source_and_a_clean_name() {
    assert_eq!(check_link(GITLAB, "jdoe"), Ok(()));
    assert_eq!(check_link("gl", "J. Doe"), Ok(()));
    assert_eq!(check_link(PLATFORM, "jdoe"), Err(EventError::ExternalActorOnPlatform));
    assert_eq!(
        check_link("GitLab", "jdoe"),
        Err(EventError::Source("GitLab".to_owned()))
    );
    assert_eq!(check_link("g", "jdoe"), Err(EventError::Source("g".to_owned())));
    for name in ["", " jdoe", "jdoe ", "jd\u{202e}oe", "jd\u{200b}oe"] {
        assert_eq!(check_link(GITLAB, name), Err(EventError::ActorName), "{name:?}");
    }
    let longest = "a".repeat(MAX_ACTOR_NAME_LEN);
    assert_eq!(check_link(GITLAB, &longest), Ok(()));
    assert_eq!(check_link(GITLAB, &format!("{longest}a")), Err(EventError::ActorName));
}
