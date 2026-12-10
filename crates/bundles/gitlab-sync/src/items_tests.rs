use super::*;
use crate::recorded::{Recorded, block_on};

fn recorded() -> Recorded {
    Recorded::load("work_items")
}

fn issue(title: &str, state: State) -> Issue {
    Issue {
        id: 9001,
        iid: 1,
        project_id: 101,
        title: title.to_owned(),
        state,
        description: Some(marker(1)),
        web_url: "https://git.example.test/ulb/it/web/portal/-/issues/1".to_owned(),
        created_at: "2026-11-20T08:00:00.000Z".to_owned(),
        updated_at: "2026-11-20T08:00:00.000Z".to_owned(),
        author: None,
    }
}

#[test]
fn a_project_belongs_to_the_unit_of_its_team() {
    use crate::structure::{Link, fetch};
    let structure = block_on(fetch(&Recorded::load("healthy"), "ulb/it")).expect("structure");
    let unlinked = structure.clone();
    let linked = structure.with_links(&[Link { unit: 7, group: 11 }]);
    assert_eq!(owner(&linked, 101), Some(7), "ulb/it/web/portal");
    assert_eq!(
        owner(&linked, 102),
        Some(7),
        "a deeper group's project stays with its team"
    );
    assert_eq!(owner(&linked, 103), None, "team data has no unit");
    assert_eq!(owner(&linked, 104), None, "the handbook belongs to no team");
    assert_eq!(owner(&linked, 999), None);
    assert_eq!(owner(&unlinked, 101), None);
}

#[test]
fn states_have_names_and_events() {
    assert_eq!(State::Opened.as_str(), "opened");
    assert_eq!(State::Closed.as_str(), "closed");
    assert_eq!(State::parse("opened"), Some(State::Opened));
    assert_eq!(State::parse("closed"), Some(State::Closed));
    assert_eq!(State::parse("locked"), None);
    assert_eq!(State::Opened.event(), "reopen");
    assert_eq!(State::Closed.event(), "close");
}

#[test]
fn the_marker_names_exactly_one_work_item() {
    assert_eq!(marker(7), "<!-- ulb:WI-7 -->");
    assert_eq!(marked_item("text\n\n<!-- ulb:WI-7 -->"), Some(7));
    assert_eq!(marked_item(&marker(21)), Some(21));
    for other in [
        "",
        "ulb:WI-7",
        "<!-- ulb:WI- -->",
        "<!-- ulb:WI-7x -->",
        "<!-- ulb:WI--7 -->",
        "<!-- ulb:WI-7",
        "<!-- ulb:WI-99999999999999999999999 -->",
    ] {
        assert_eq!(marked_item(other), None, "{other}");
    }
}

#[test]
fn titles_are_trimmed_and_bounded() {
    assert_eq!(check_title("  Export  "), Ok("Export".to_owned()));
    assert_eq!(check_title(&"a".repeat(MAX_TITLE)), Ok("a".repeat(MAX_TITLE)));
    assert_eq!(
        check_title(&"ä".repeat(MAX_TITLE)),
        Ok("ä".repeat(MAX_TITLE)),
        "characters, not bytes"
    );
    for wrong in ["", "   ", &"a".repeat(MAX_TITLE + 1)] {
        assert_eq!(
            check_title(wrong),
            Err("the title needs 1 to 255 characters".to_owned())
        );
    }
    assert_eq!(
        check_title("Export\nnow"),
        Err("the title must not hold control characters".to_owned())
    );
}

#[test]
fn a_change_changes_something_with_a_checked_title() {
    assert_eq!(Change::default().checked(), Err("give a title or a state".to_owned()));
    let state = Change {
        title: None,
        state: Some(State::Closed),
    };
    assert_eq!(state.clone().checked(), Ok(state));
    let title = Change {
        title: Some(" Neu ".to_owned()),
        state: Some(State::Opened),
    };
    assert_eq!(
        title.checked(),
        Ok(Change {
            title: Some("Neu".to_owned()),
            state: Some(State::Opened),
        })
    );
    assert!(
        Change {
            title: Some(String::new()),
            state: None,
        }
        .checked()
        .is_err()
    );
}

#[test]
fn requests_are_built_as_gitlab_documents_them() {
    let create = create(101, 7, "Export");
    assert_eq!(create.key(), "POST /api/v4/projects/101/issues");
    assert_eq!(
        create.body,
        Some(json!({ "title": "Export", "description": "<!-- ulb:WI-7 -->" }))
    );
    assert_eq!(
        find_marked(101, 7).page(1).key(),
        "GET /api/v4/projects/101/issues?search=ulb%3AWI-7&in=description&per_page=100&page=1"
    );
    let both = Change {
        title: Some("Neu".to_owned()),
        state: Some(State::Closed),
    };
    let update = update(101, 3, &both);
    assert_eq!(update.key(), "PUT /api/v4/projects/101/issues/3");
    assert_eq!(update.body, Some(json!({ "title": "Neu", "state_event": "close" })));
    let reopen = Change {
        title: None,
        state: Some(State::Opened),
    };
    assert_eq!(
        super::update(101, 3, &reopen).body,
        Some(json!({ "state_event": "reopen" }))
    );
    assert_eq!(
        changed_since(10, None).target(),
        "/api/v4/groups/10/issues?scope=all&state=all&order_by=updated_at&sort=asc"
    );
    assert_eq!(
        changed_since(10, Some("2026-11-21T11:00:00.000Z")).target(),
        "/api/v4/groups/10/issues?scope=all&state=all&order_by=updated_at&sort=asc&updated_after=2026-11-21T11%3A00%3A00.000Z"
    );
}

#[test]
fn a_new_work_item_becomes_a_new_issue_with_its_marker() {
    let gitlab = recorded();
    let issue = block_on(ensure_created(&gitlab, 101, 1, "Katalogexport beschleunigen")).expect("created");
    assert_eq!((issue.id, issue.iid, issue.project_id), (9001, 1, 101));
    assert_eq!(issue.marked_item(), Some(1));
    assert_eq!(issue.state, State::Opened);
    assert_eq!(issue.web_url, "https://git.example.test/ulb/it/web/portal/-/issues/1");
    assert_eq!(
        issue.author,
        Some(Person {
            name: "Platform Bot".to_owned()
        })
    );
    assert_eq!(
        gitlab.seen(),
        vec![
            "GET /api/v4/projects/101/issues?search=ulb%3AWI-1&in=description&per_page=100&page=1".to_owned(),
            "POST /api/v4/projects/101/issues".to_owned(),
        ]
    );
    assert_eq!(
        gitlab.bodies()[1],
        Some(json!({ "title": "Katalogexport beschleunigen", "description": "<!-- ulb:WI-1 -->" }))
    );
}

#[test]
fn a_repeated_delivery_finds_the_issue_instead_of_creating_a_second() {
    let gitlab = recorded();
    let issue = block_on(ensure_created(&gitlab, 101, 2, "Suche im Portal")).expect("found");
    assert_eq!(
        issue.id, 9002,
        "WI-21's marker contains `ulb:WI-2` but names another item"
    );
    assert_eq!(issue.marked_item(), Some(2));
    assert_eq!(gitlab.seen().len(), 1, "no POST");
}

#[test]
fn a_change_is_sent_and_gitlabs_answer_returned() {
    let gitlab = recorded();
    let change = Change {
        title: None,
        state: Some(State::Closed),
    };
    let issue = block_on(apply(&gitlab, 101, 1, &change)).expect("changed");
    assert_eq!(issue.state, State::Closed);
    assert_eq!(issue.updated_at, "2026-11-20T09:00:00.000Z");
    assert_eq!(gitlab.bodies(), vec![Some(json!({ "state_event": "close" }))]);
    assert_eq!(
        block_on(apply(&gitlab, 101, 404, &change)),
        Err(Failure::NotFound("/projects/101/issues/404".to_owned()))
    );
}

#[test]
fn the_pull_reads_the_changed_issues_oldest_first() {
    let gitlab = recorded();
    let first = block_on(changed(&gitlab, 10, None)).expect("pulled");
    let ids: Vec<u64> = first.iter().map(|issue| issue.id).collect();
    assert_eq!(ids, vec![9001, 9101, 9201]);
    assert_eq!(first[1].marked_item(), None, "created in GitLab");
    assert_eq!(first[2].description, None);
    assert_eq!(
        first[1].author,
        Some(Person {
            name: "Grace Hopper".to_owned()
        })
    );
    let after = cursor(&first, None);
    assert_eq!(after, Some("2026-11-21T11:00:00.000Z"));
    let second = block_on(changed(&gitlab, 10, after)).expect("pulled");
    assert_eq!(second.len(), 2);
    let after = cursor(&second, after);
    assert_eq!(
        after,
        Some("2026-11-22T07:30:00.000+01:00"),
        "06:30 UTC is later than 11:00 the day before"
    );
    let third = block_on(changed(&gitlab, 10, after)).expect("pulled");
    assert_eq!(cursor(&third, after), after);
}

#[test]
fn the_cursor_keeps_its_place_without_readable_news() {
    assert_eq!(cursor(&[], None), None);
    assert_eq!(
        cursor(&[], Some("2026-11-21T11:00:00.000Z")),
        Some("2026-11-21T11:00:00.000Z")
    );
    let mut unreadable = issue("x", State::Opened);
    unreadable.updated_at = "yesterday".to_owned();
    assert_eq!(
        cursor(std::slice::from_ref(&unreadable), Some("2026-11-21T11:00:00.000Z")),
        Some("2026-11-21T11:00:00.000Z")
    );
    let older = issue("x", State::Opened);
    assert_eq!(
        cursor(std::slice::from_ref(&older), Some("2026-11-21T11:00:00.000Z")),
        Some("2026-11-21T11:00:00.000Z")
    );
}

#[test]
fn a_pulled_issue_is_new_changed_or_the_same() {
    let stored = Snapshot {
        title: "Export".to_owned(),
        state: State::Opened,
    };
    assert_eq!(compare(None, &issue("Export", State::Opened)), Pulled::New);
    assert_eq!(compare(Some(&stored), &issue("Export", State::Opened)), Pulled::Same);
    assert_eq!(
        compare(Some(&stored), &issue("Export", State::Closed)),
        Pulled::Changed {
            before: stored.clone(),
            after: Snapshot {
                title: "Export".to_owned(),
                state: State::Closed,
            },
        }
    );
    assert!(matches!(
        compare(Some(&stored), &issue("Export 2", State::Opened)),
        Pulled::Changed { .. }
    ));
    assert_eq!(
        issue("Export", State::Closed).snapshot().to_value(),
        json!({ "title": "Export", "state": "closed" })
    );
}

#[test]
fn one_change_of_an_issue_has_one_id() {
    assert_eq!(
        change_id(&issue("Export", State::Opened)),
        "issue/9001/2026-11-20T08:00:00.000Z"
    );
}

#[test]
fn gitlab_time_stamps_become_milliseconds() {
    assert_eq!(millis("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(millis("1970-01-01T00:00:01.5Z"), Some(1500));
    assert_eq!(millis("2026-11-20T08:00:00.000Z"), Some(1_795_161_600_000));
    assert_eq!(millis("2026-11-20T09:00:00.000+01:00"), Some(1_795_161_600_000));
    assert_eq!(millis("2026-11-20T07:30:00.000-00:30"), Some(1_795_161_600_000));
    assert_eq!(millis("2000-03-01T00:00:00Z"), Some(951_868_800_000), "leap year");
    assert_eq!(millis("2026-11-20T08:00:00.123456Z"), Some(1_795_161_600_123));
    for wrong in [
        "",
        "2026-11-20",
        "2026-11-20T08:00:00",
        "2026-13-20T08:00:00Z",
        "2026-00-20T08:00:00Z",
        "2026-11-32T08:00:00Z",
        "2026-11-00T08:00:00Z",
        "2026-11-20T24:00:00Z",
        "2026-11-20T08:60:00Z",
        "2026-11-20T08:00:61Z",
        "2026-11-20T08:00Z",
        "2026-11-20T08:00:00+0100",
        "2026-11-20Tab:00:00Z",
        "2026-11-20T08:00:00.xZ",
        "2026-11-20-01T08:00:00Z",
    ] {
        assert_eq!(millis(wrong), None, "{wrong}");
    }
}

#[test]
fn only_passing_failures_are_worth_retrying() {
    let failures = [
        (Failure::Unreachable("timeout".to_owned()), true),
        (Failure::Refused(401), true),
        (Failure::Status(429), true),
        (Failure::Status(500), true),
        (Failure::Status(503), true),
        (Failure::Status(400), false),
        (Failure::Status(422), false),
        (Failure::Status(499), false),
        (Failure::NotFound("/projects/1".to_owned()), false),
        (Failure::Invalid("shape".to_owned()), false),
        (Failure::TooLong("/groups/1/issues".to_owned()), false),
    ];
    for (failure, retry) in failures {
        assert_eq!(worth_retrying(&failure), retry, "{failure}");
    }
}
