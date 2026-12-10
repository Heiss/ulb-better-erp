use super::*;

fn values() -> Values {
    Values {
        ticket: "TK-17".into(),
        subject: "Drucker streikt".into(),
        requester: "Rita".into(),
        desk: "IT-Service".into(),
    }
}

#[test]
fn placeholders_are_filled_in_for_the_ticket() {
    let text = "Hallo {{requester}},\nzu {{ticket}} ({{ subject }}): {{desk}} kümmert sich. {{ticket}}";
    assert_eq!(
        render(text, &values()),
        "Hallo Rita,\nzu TK-17 (Drucker streikt): IT-Service kümmert sich. TK-17"
    );
    assert_eq!(render("ohne Platzhalter {x}", &values()), "ohne Platzhalter {x}");
}

#[test]
fn the_placeholders_are_listed_as_written() {
    assert_eq!(
        placeholders(),
        ["{{ticket}}", "{{subject}}", "{{requester}}", "{{desk}}"]
    );
}

#[test]
fn unknown_or_unclosed_placeholders_are_refused() {
    assert_eq!(
        check_template("Hallo {{agent}}"),
        Err(TextBlockError::UnknownPlaceholder("agent".into()))
    );
    assert_eq!(
        TextBlockError::UnknownPlaceholder("agent".into()).to_string(),
        "Den Platzhalter {{agent}} gibt es nicht."
    );
    assert_eq!(check_template("Hallo {{ticket"), Err(TextBlockError::Unclosed));
    assert_eq!(check_template("  Hallo {{ticket}}  "), Ok("Hallo {{ticket}}".into()));
    // A stored template that no longer parses is shown as it is.
    assert_eq!(render("Hallo {{agent}}", &values()), "Hallo {{agent}}");
}

#[test]
fn empty_and_too_long_texts_are_refused() {
    assert_eq!(check_template(" \n "), Err(TextBlockError::EmptyBody));
    let long = "a".repeat(MAX_BODY_CHARS + 1);
    assert_eq!(
        check_template(&long),
        Err(TextBlockError::BodyTooLong(MAX_BODY_CHARS + 1))
    );
    assert!(check_template(&"a".repeat(MAX_BODY_CHARS)).is_ok());
    assert_eq!(check_title("  "), Err(TextBlockError::EmptyTitle));
    assert_eq!(check_title(" Erste\n Antwort "), Ok("Erste Antwort".into()));
    assert_eq!(
        check_title(&"ä".repeat(MAX_TITLE_CHARS)),
        Ok("ä".repeat(MAX_TITLE_CHARS))
    );
    assert_eq!(
        check_title(&"ä".repeat(MAX_TITLE_CHARS + 1)),
        Err(TextBlockError::TitleTooLong(MAX_TITLE_CHARS + 1))
    );
}

#[test]
fn a_filled_in_text_fits_an_entry() {
    let mut long = values();
    long.subject = "x".repeat(MAX_BODY_CHARS);
    let text = render("a {{subject}}", &long);
    assert_eq!(text.chars().count(), MAX_BODY_CHARS);
    assert!(text.starts_with("a x"));
}
