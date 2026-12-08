use super::*;

#[test]
fn kinds_are_dotted_lower_case_names() {
    for good in [
        "mail.send",
        "gitlab.issue.update",
        "webhook.deliver",
        "a.b",
        "x1.y-2",
        "test.v2",
    ] {
        assert_eq!(
            Kind::new(good).map(|kind| kind.as_str().to_owned()),
            Ok(good.to_owned())
        );
    }
    for bad in [
        "",
        "mail",
        ".send",
        "mail.",
        "Mail.send",
        "mail.Send",
        "mail..send",
        "1mail.send",
        "mail.-send",
        "mail.se nd",
        "mail.sénd",
        "mail_x.send",
    ] {
        assert_eq!(Kind::new(bad), Err(OutboxError::Kind(bad.to_owned())), "{bad}");
    }
}

#[test]
fn a_kind_has_at_most_64_bytes() {
    let longest = format!("a.{}", "b".repeat(KIND_MAX - 2));
    assert!(Kind::new(&longest).is_ok());
    let too_long = format!("a.{}", "b".repeat(KIND_MAX - 1));
    assert!(Kind::new(&too_long).is_err());
}

#[test]
fn dedupe_keys_are_short_printable_and_not_empty() {
    assert_eq!(
        DedupeKey::new("ticket-42-created/mail 7").map(|key| key.as_str().to_owned()),
        Ok("ticket-42-created/mail 7".to_owned())
    );
    assert!(DedupeKey::new(&"k".repeat(KEY_MAX)).is_ok());
    assert!(DedupeKey::new("ä").is_ok());
    for bad in [
        String::new(),
        "k".repeat(KEY_MAX + 1),
        "a\nb".to_owned(),
        "a\u{0}b".to_owned(),
        "tab\t".to_owned(),
    ] {
        assert_eq!(DedupeKey::new(&bad), Err(OutboxError::Key), "{bad:?}");
    }
}

#[test]
fn every_status_round_trips_through_its_name() {
    for status in Status::ALL {
        assert_eq!(Status::parse(status.as_str()), Ok(status));
        assert_eq!(status.to_string(), status.as_str());
    }
    assert_eq!(
        Status::ALL.map(Status::as_str),
        ["pending", "running", "done", "failed"]
    );
    assert_eq!(Status::parse("Done"), Err(OutboxError::Status("Done".to_owned())));
}

#[test]
fn pending_and_expired_running_entries_are_due() {
    assert!(is_due(Status::Pending, 100, 100));
    assert!(is_due(Status::Pending, 99, 100));
    assert!(!is_due(Status::Pending, 101, 100));
    assert!(is_due(Status::Running, 100, 100));
    assert!(!is_due(Status::Running, 101, 100));
    assert!(!is_due(Status::Done, 0, 100));
    assert!(!is_due(Status::Failed, 0, 100));
}

#[test]
fn the_default_schedule_doubles_from_30_seconds() {
    let policy = RetryPolicy::default();
    assert_eq!(policy, RetryPolicy::DEFAULT);
    let waits: Vec<i64> = (1..policy.max_attempts)
        .map(|failed| policy.delay_after(failed))
        .collect();
    assert_eq!(waits, [30, 60, 120, 240, 480, 960, 1920]);
    assert_eq!(waits.iter().sum::<i64>(), 3810);
}

#[test]
fn waits_are_capped_and_never_overflow() {
    let policy = RetryPolicy {
        max_attempts: 100,
        first_delay: 10,
        max_delay: 50,
    };
    assert_eq!(policy.delay_after(0), 10);
    assert_eq!(policy.delay_after(3), 40);
    assert_eq!(policy.delay_after(4), 50);
    assert_eq!(policy.delay_after(u32::MAX), 50);
    let huge = RetryPolicy {
        max_attempts: 2,
        first_delay: i64::MAX / 2,
        max_delay: i64::MAX,
    };
    assert_eq!(huge.delay_after(40), i64::MAX);
}

#[test]
fn a_delivered_entry_is_done() {
    let next = after_attempt(&RetryPolicy::DEFAULT, 1, Outcome::Delivered, 1000);
    assert_eq!(next, Next::Done);
    assert_eq!(next.status(), Status::Done);
}

#[test]
fn a_temporary_failure_waits_by_the_schedule() {
    let policy = RetryPolicy::DEFAULT;
    let next = after_attempt(&policy, 1, Outcome::Retry("timeout".into()), 1000);
    assert_eq!(
        next,
        Next::RetryAt {
            at: 1030,
            error: "timeout".into()
        }
    );
    assert_eq!(next.status(), Status::Pending);
    assert_eq!(
        after_attempt(&policy, 7, Outcome::Retry("503".into()), 1000),
        Next::RetryAt {
            at: 2920,
            error: "503".into()
        }
    );
}

#[test]
fn the_last_attempt_fails_for_the_operator() {
    let policy = RetryPolicy {
        max_attempts: 3,
        first_delay: 1,
        max_delay: 10,
    };
    assert!(matches!(
        after_attempt(&policy, 2, Outcome::Retry("x".into()), 0),
        Next::RetryAt { .. }
    ));
    let next = after_attempt(&policy, 3, Outcome::Retry("down".into()), 0);
    assert_eq!(next, Next::Failed { error: "down".into() });
    assert_eq!(next.status(), Status::Failed);
    assert_eq!(
        after_attempt(&policy, 4, Outcome::Retry("down".into()), 0),
        Next::Failed { error: "down".into() }
    );
}

#[test]
fn a_rejection_fails_at_once() {
    let next = after_attempt(
        &RetryPolicy::DEFAULT,
        1,
        Outcome::Reject("422 invalid address".into()),
        0,
    );
    assert_eq!(
        next,
        Next::Failed {
            error: "422 invalid address".into()
        }
    );
}

#[test]
fn stored_errors_are_shortened_by_characters() {
    let long = "ä".repeat(ERROR_MAX + 5);
    assert_eq!(shorten(&long).chars().count(), ERROR_MAX);
    assert_eq!(shorten("short"), "short");
    match after_attempt(&RetryPolicy::DEFAULT, 1, Outcome::Reject(long.clone()), 0) {
        Next::Failed { error } => assert_eq!(error.chars().count(), ERROR_MAX),
        other => panic!("{other:?}"),
    }
    match after_attempt(&RetryPolicy::DEFAULT, 1, Outcome::Retry(long.clone()), 0) {
        Next::RetryAt { error, .. } => assert_eq!(error.chars().count(), ERROR_MAX),
        other => panic!("{other:?}"),
    }
    match after_attempt(&RetryPolicy::DEFAULT, 8, Outcome::Retry(long), 0) {
        Next::Failed { error } => assert_eq!(error.chars().count(), ERROR_MAX),
        other => panic!("{other:?}"),
    }
}

#[test]
fn only_failed_entries_can_be_retried() {
    assert_eq!(check_retry(Status::Failed), Ok(()));
    for status in [Status::Pending, Status::Running, Status::Done] {
        assert_eq!(check_retry(status), Err(OutboxError::NotFailed(status)));
    }
    assert_eq!(
        OutboxError::NotFailed(Status::Done).to_string(),
        "only a failed entry can be retried; this one is done"
    );
}

#[test]
fn the_lease_outlives_a_slow_attempt() {
    // A handler gets a job timeout below the lease (src/outbox), so a live
    // attempt is never claimed twice.
    assert_eq!(LEASE_SECONDS, 300);
}
