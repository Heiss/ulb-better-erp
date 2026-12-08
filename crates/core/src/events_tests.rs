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

fn redaction() -> Redaction {
    Redaction {
        event_id: 9,
        fields: vec!["name".to_owned(), "email".to_owned(), "name".to_owned()],
        blank_actor_name: false,
        reason: "Antrag nach Art. 17 vom 2026-12-08".to_owned(),
        actor: Actor::Account(1),
    }
}

#[test]
fn a_redaction_sorts_its_fields_and_drops_repeats() {
    let checked = redaction().check().expect("valid");
    assert_eq!(checked.fields, ["email", "name"]);
    assert_eq!(checked.event_id, 9);
    assert!(
        Redaction {
            actor: Actor::System,
            ..redaction()
        }
        .check()
        .is_ok()
    );
}

#[test]
fn a_redaction_needs_something_to_redact() {
    let none = Redaction {
        fields: Vec::new(),
        ..redaction()
    };
    assert_eq!(none.clone().check(), Err(RedactError::Nothing));
    assert!(
        Redaction {
            blank_actor_name: true,
            ..none
        }
        .check()
        .is_ok()
    );
}

#[test]
fn a_redaction_needs_a_clean_reason_of_ten_to_five_hundred_characters() {
    for reason in ["x".repeat(10), "x".repeat(500), "ä".repeat(500)] {
        assert!(
            Redaction {
                reason: reason.clone(),
                ..redaction()
            }
            .check()
            .is_ok(),
            "{reason}"
        );
    }
    for reason in [
        "x".repeat(9),
        "x".repeat(501),
        " Antrag Art. 17".to_owned(),
        "Antrag\u{202E} Art. 17".to_owned(),
    ] {
        assert_eq!(
            Redaction {
                reason: reason.clone(),
                ..redaction()
            }
            .check(),
            Err(RedactError::Reason),
            "{reason:?}"
        );
    }
}

#[test]
fn a_redaction_refuses_bad_or_too_many_fields() {
    for field in [
        String::new(),
        " name".to_owned(),
        "x".repeat(129),
        "na\u{200B}me".to_owned(),
    ] {
        assert_eq!(
            Redaction {
                fields: vec![field.clone()],
                ..redaction()
            }
            .check(),
            Err(RedactError::Field(field.clone())),
            "{field:?}"
        );
    }
    assert!(
        Redaction {
            fields: vec!["x".repeat(128)],
            ..redaction()
        }
        .check()
        .is_ok()
    );
    let many = |count: usize| (0..count).map(|index| format!("f{index}")).collect::<Vec<_>>();
    assert!(
        Redaction {
            fields: many(MAX_REDACT_FIELDS),
            ..redaction()
        }
        .check()
        .is_ok()
    );
    assert_eq!(
        Redaction {
            fields: many(MAX_REDACT_FIELDS + 1),
            ..redaction()
        }
        .check(),
        Err(RedactError::TooManyFields)
    );
}

#[test]
fn only_an_account_or_the_system_redacts() {
    assert_eq!(
        Redaction {
            actor: Actor::External("jdoe".to_owned()),
            ..redaction()
        }
        .check(),
        Err(RedactError::ExternalActor)
    );
}

#[test]
fn every_redaction_refusal_has_its_own_text() {
    let texts: Vec<String> = [
        RedactError::Nothing,
        RedactError::Field("x".to_owned()),
        RedactError::TooManyFields,
        RedactError::Reason,
        RedactError::ExternalActor,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let mut distinct = texts.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), texts.len(), "{texts:?}");
}
