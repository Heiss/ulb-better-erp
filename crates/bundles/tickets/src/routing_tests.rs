use super::*;

#[test]
fn a_member_takes_a_free_ticket_and_keeps_their_own() {
    assert_eq!(assign_self(7, None, true), Ok(Assignment::Assign));
    assert_eq!(assign_self(7, Some(7), true), Ok(Assignment::Unchanged));
}

#[test]
fn a_ticket_held_by_someone_else_is_not_taken_over() {
    assert_eq!(assign_self(7, Some(8), true), Err(RoutingError::Taken));
}

#[test]
fn only_members_of_the_team_assign_themselves() {
    assert_eq!(assign_self(7, None, false), Err(RoutingError::NotMember));
    // Even their own old assignment does not let a former member keep it.
    assert_eq!(assign_self(7, Some(7), false), Err(RoutingError::NotMember));
}

#[test]
fn the_holder_or_who_routes_gives_a_ticket_back() {
    assert_eq!(release(7, Some(7), false), Ok(Assignment::Release));
    assert_eq!(release(7, Some(8), true), Ok(Assignment::Release));
    assert_eq!(release(7, Some(8), false), Err(RoutingError::NotYours));
    assert_eq!(release(7, None, false), Ok(Assignment::Unchanged));
    assert_eq!(release(7, None, true), Ok(Assignment::Unchanged));
}

#[test]
fn a_push_names_another_space() {
    assert_eq!(check_route(3, 4), Ok(()));
    assert_eq!(check_route(3, 3), Err(RoutingError::SameSpace));
}

#[test]
fn refusals_carry_their_status() {
    assert_eq!(RoutingError::Taken.status(), 409);
    assert_eq!(RoutingError::NotMember.status(), 403);
    assert_eq!(RoutingError::NotYours.status(), 403);
    assert_eq!(RoutingError::SameSpace.status(), 422);
    assert_eq!(RoutingError::NothingToPull.status(), 404);
    assert!(RoutingError::Taken.to_string().contains("bereits"));
    assert!(RoutingError::NothingToPull.to_string().contains("Kein"));
}

fn suggestion(space_id: Option<u64>, assignee_id: Option<u64>, reason: &str) -> Suggestion {
    Suggestion {
        source: "ai-agent".into(),
        space_id,
        assignee_id,
        reason: reason.into(),
    }
}

#[test]
fn suggestions_name_only_allowed_targets() {
    let offered = vec![
        suggestion(Some(2), None, "Drucker gehören zu Team 2"),
        suggestion(Some(9), None, "unbekannter Raum"),
        suggestion(None, Some(5), "kennt das System"),
        suggestion(None, Some(6), "nicht im Team"),
        suggestion(None, None, "ohne Ziel"),
        suggestion(Some(2), None, "   "),
    ];
    let kept = keep_suggestions(offered, &[1, 2], &[5]);
    assert_eq!(
        kept,
        vec![
            suggestion(Some(2), None, "Drucker gehören zu Team 2"),
            suggestion(None, Some(5), "kennt das System"),
        ]
    );
}

#[test]
fn a_suggestion_with_space_and_person_needs_both_allowed() {
    let kept = keep_suggestions(vec![suggestion(Some(2), Some(6), "x")], &[2], &[5]);
    assert_eq!(kept, Vec::new());
    let kept = keep_suggestions(vec![suggestion(Some(2), Some(5), "x")], &[2], &[5]);
    assert_eq!(kept.len(), 1);
}

#[test]
fn suggestions_are_trimmed_cut_and_counted() {
    let long = format!("  {}  ", "ä".repeat(MAX_REASON_CHARS + 10));
    let kept = keep_suggestions(vec![suggestion(Some(1), None, &long)], &[1], &[]);
    assert_eq!(kept[0].reason.chars().count(), MAX_REASON_CHARS);
    assert!(!kept[0].reason.starts_with(' '));
    let many = (0..MAX_SUGGESTIONS + 3)
        .map(|n| suggestion(Some(1), None, &format!("Grund {n}")))
        .collect();
    let kept = keep_suggestions(many, &[1], &[]);
    assert_eq!(kept.len(), MAX_SUGGESTIONS);
    assert_eq!(kept[0].reason, "Grund 0");
}
