use super::*;

fn entry(id: u64, side: Side, author_id: u64) -> Entry {
    Entry {
        id,
        side,
        author_id: Some(author_id),
        author: Some(format!("Person {author_id}")),
        body: format!("Eintrag {id}"),
        internal: false,
        at: "2026-12-10T06:00:00Z".into(),
    }
}

#[test]
fn a_subject_is_one_trimmed_line_neither_empty_nor_too_long() {
    assert_eq!(
        check_subject("  Drucker\r\n   streikt \t"),
        Ok("Drucker streikt".to_owned())
    );
    assert_eq!(check_subject(" \t\n"), Err(TicketError::EmptySubject));
    assert_eq!(check_subject(""), Err(TicketError::EmptySubject));
    let longest = "ä".repeat(MAX_SUBJECT_CHARS);
    assert_eq!(check_subject(&longest), Ok(longest.clone()));
    assert_eq!(
        check_subject(&format!("{longest}x")),
        Err(TicketError::SubjectTooLong(MAX_SUBJECT_CHARS + 1))
    );
    assert_eq!(check_subject(&format!("  {longest}  ")), Ok(longest));
}

#[test]
fn a_body_is_trimmed_keeps_its_lines_and_is_neither_empty_nor_too_long() {
    assert_eq!(
        check_body("  Zeile 1\n\nZeile 2 \n"),
        Ok("Zeile 1\n\nZeile 2".to_owned())
    );
    assert_eq!(check_body(" \n"), Err(TicketError::EmptyBody));
    let longest = "ß".repeat(MAX_BODY_CHARS);
    assert_eq!(check_body(&longest), Ok(longest.clone()));
    assert_eq!(
        check_body(&format!("{longest}x")),
        Err(TicketError::BodyTooLong(MAX_BODY_CHARS + 1))
    );
}

#[test]
fn a_desk_name_is_one_trimmed_line_neither_empty_nor_too_long() {
    assert_eq!(check_desk_name(" IT-\nService "), Ok("IT- Service".to_owned()));
    assert_eq!(check_desk_name("  "), Err(TicketError::EmptyDeskName));
    let longest = "x".repeat(MAX_DESK_NAME_CHARS);
    assert_eq!(check_desk_name(&longest), Ok(longest.clone()));
    assert_eq!(
        check_desk_name(&format!("{longest}y")),
        Err(TicketError::DeskNameTooLong(MAX_DESK_NAME_CHARS + 1))
    );
}

#[test]
fn errors_speak_german_with_the_numbers() {
    assert_eq!(TicketError::EmptySubject.to_string(), "Der Betreff ist leer.");
    assert_eq!(
        TicketError::SubjectTooLong(201).to_string(),
        "Der Betreff hat 201 Zeichen, höchstens 200 sind erlaubt."
    );
    assert_eq!(TicketError::EmptyBody.to_string(), "Der Text ist leer.");
    assert_eq!(
        TicketError::BodyTooLong(20_001).to_string(),
        "Der Text hat 20001 Zeichen, höchstens 20000 sind erlaubt."
    );
    assert_eq!(
        TicketError::EmptyDeskName.to_string(),
        "Der Name der Anlaufstelle ist leer."
    );
    assert_eq!(
        TicketError::DeskNameTooLong(81).to_string(),
        "Der Name der Anlaufstelle hat 81 Zeichen, höchstens 80 sind erlaubt."
    );
}

#[test]
fn the_page_size_defaults_and_stays_within_bounds() {
    assert_eq!(page_size(None), DEFAULT_PAGE);
    assert_eq!(page_size(Some(0)), 1);
    assert_eq!(page_size(Some(1)), 1);
    assert_eq!(page_size(Some(MAX_PAGE)), MAX_PAGE);
    assert_eq!(page_size(Some(MAX_PAGE + 1)), MAX_PAGE);
}

#[test]
fn a_ticket_id_is_an_artifact_id() {
    assert_eq!(ticket_id(17), "TK-17");
    assert_eq!(
        ticket_id(17)
            .parse::<ulb_core::reference::RefId>()
            .map(|id| id.to_string()),
        Ok("TK-17".to_owned())
    );
}

#[test]
fn a_mail_subject_carries_the_tag_once() {
    assert_eq!(tagged_subject(17, "Drucker streikt"), "[TK-17] Drucker streikt");
    assert_eq!(
        tagged_subject(17, "AW: [TK-17] Drucker streikt"),
        "AW: [TK-17] Drucker streikt"
    );
    // Another ticket's tag does not count.
    assert_eq!(tagged_subject(17, "[TK-171] Drucker"), "[TK-17] [TK-171] Drucker");
}

#[test]
fn a_reply_finds_its_ticket_by_the_tag() {
    assert_eq!(tagged_ticket("AW: [TK-17] Drucker streikt"), Some(17));
    assert_eq!(tagged_ticket("[TK-17]"), Some(17));
    assert_eq!(tagged_ticket("Drucker streikt"), None);
    assert_eq!(tagged_ticket(""), None);
    // Round trip.
    assert_eq!(tagged_ticket(&tagged_subject(5, "Hallo")), Some(5));
}

#[test]
fn malformed_tags_are_skipped() {
    // The first valid tag wins; malformed ones are skipped.
    assert_eq!(tagged_ticket("[TK-] [TK-07] [TK-x1] [TK-9 [TK-42] [TK-43]"), Some(42));
    assert_eq!(tagged_ticket("[TK-12"), None);
    assert_eq!(tagged_ticket("[tk-12]"), None);
    assert_eq!(tagged_ticket("[WI-12]"), None);
    // Too many digits are no ID.
    assert_eq!(tagged_ticket(&format!("[TK-{}]", "9".repeat(16))), None);
    assert_eq!(
        tagged_ticket(&format!("[TK-{}]", "9".repeat(15))),
        Some(999_999_999_999_999)
    );
    // Round trip.
    assert_eq!(tagged_ticket(&tagged_subject(5, "Hallo")), Some(5));
}

#[test]
fn sides_round_trip_and_unknown_values_are_the_team() {
    for side in [Side::Requester, Side::Team] {
        assert_eq!(Side::parse(side.as_str()), side);
    }
    assert_eq!(Side::parse("requester"), Side::Requester);
    assert_eq!(Side::parse("team"), Side::Team);
    assert_eq!(Side::parse("anything"), Side::Team);
    assert_eq!(
        serde_json::to_value(Side::Requester).ok(),
        Some(serde_json::json!("requester"))
    );
}

#[test]
fn team_authors_are_hidden_from_who_may_not_see_the_team() {
    let all = vec![
        entry(1, Side::Requester, 5),
        entry(2, Side::Team, 7),
        entry(3, Side::Team, 9),
    ];

    let mut seen = all.clone();
    hide_team_authors(seen.iter_mut(), 5, true);
    assert_eq!(seen, all);

    let mut hidden = all.clone();
    hide_team_authors(hidden.iter_mut(), 9, false);
    assert_eq!(hidden[0], all[0], "the requester keeps their name");
    assert_eq!((hidden[1].author_id, hidden[1].author.clone()), (None, None));
    assert_eq!(hidden[1].body, all[1].body);
    assert_eq!(hidden[2], all[2], "the reader's own entry keeps its author");
}
