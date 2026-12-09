use super::*;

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
