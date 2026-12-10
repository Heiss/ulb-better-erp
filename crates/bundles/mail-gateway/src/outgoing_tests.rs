use super::*;

fn addr(text: &str) -> Address {
    Address::parse(text).unwrap()
}

fn mail() -> OutgoingMail {
    OutgoingMail {
        to: vec![addr("max@example.org")],
        cc: Vec::new(),
        reply_to: None,
        subject: "Ihre Anfrage".to_owned(),
        text: "Guten Tag".to_owned(),
        in_reply_to: None,
        references: Vec::new(),
        auto: Auto::Generated,
    }
}

#[test]
fn a_plain_mail_passes() {
    assert_eq!(mail().check(), Ok(()));
}

#[test]
fn addressees_are_needed_and_limited() {
    let mut none = mail();
    none.to.clear();
    assert_eq!(none.check(), Err(MailError::NoRecipient));

    let mut full = mail();
    full.cc = (1..MAX_RECIPIENTS)
        .map(|n| addr(&format!("p{n}@example.org")))
        .collect();
    assert_eq!(full.check(), Ok(()));
    full.cc.push(addr("one-more@example.org"));
    assert_eq!(full.check(), Err(MailError::TooManyRecipients));
}

#[test]
fn the_subject_is_one_line_of_limited_length() {
    for bad in [
        "",
        "   ",
        "Hallo\r\nBcc: x@y.de",
        "Tab\tim Betreff",
        &"ä".repeat(MAX_SUBJECT + 1),
    ] {
        let mut m = mail();
        m.subject = bad.to_owned();
        assert_eq!(m.check(), Err(MailError::Subject), "{bad:?}");
    }
    let mut longest = mail();
    longest.subject = "ü".repeat(MAX_SUBJECT);
    assert_eq!(longest.check(), Ok(()));
}

#[test]
fn the_text_is_limited_and_has_no_nul() {
    let mut m = mail();
    m.text = "a".repeat(MAX_TEXT);
    assert_eq!(m.check(), Ok(()));
    m.text.push('a');
    assert_eq!(m.check(), Err(MailError::Text));
    m.text = "a\0b".to_owned();
    assert_eq!(m.check(), Err(MailError::Text));
}

#[test]
fn thread_ids_must_be_message_ids() {
    let mut m = mail();
    m.in_reply_to = Some("abc@mail.example".to_owned());
    m.references = vec!["1@x".to_owned(), "abc@mail.example".to_owned()];
    assert_eq!(m.check(), Ok(()));
    m.references.push("<x@y>".to_owned());
    assert_eq!(m.check(), Err(MailError::MessageId("<x@y>".to_owned())));
    m.references.clear();
    m.in_reply_to = Some("no-at-sign".to_owned());
    assert_eq!(m.check(), Err(MailError::MessageId("no-at-sign".to_owned())));
}

#[test]
fn message_ids_are_printable_left_at_right() {
    for good in [
        "a@b",
        "ticket-42.mail@ulb.example",
        "x+y=z@[host]".replace(['[', ']'], "").as_str(),
    ] {
        assert!(is_message_id(good), "{good}");
    }
    let long = format!("{}@b", "a".repeat(MAX_MESSAGE_ID));
    for bad in [
        "", "@b", "a@", "a@b@c", "a b@c", "a@b\r\n", "<a@b>", "a\"@b", "ä@b", &long,
    ] {
        assert!(!is_message_id(bad), "{bad:?}");
    }
}

#[test]
fn the_same_key_gives_the_same_message_id() {
    assert_eq!(
        message_id("ticket-42.created_mail-7", "ulb.example"),
        "ticket-42.created_mail-7@ulb.example"
    );
    assert_eq!(message_id("a b", "x.de"), "k612062@x.de");
    assert_eq!(message_id("a..b", "x.de"), "k612e2e62@x.de");
    assert_eq!(message_id("", "x.de"), "k@x.de");
    assert!(is_message_id(&message_id("Grüße <und> \"so\"", "x.de")));
}

#[test]
fn smtp_codes_decide_between_retry_and_reject() {
    assert_eq!(
        after_smtp_error(Some(451), "try later"),
        Outcome::Retry("SMTP 451: try later".to_owned())
    );
    assert_eq!(
        after_smtp_error(Some(550), "no such user"),
        Outcome::Reject("SMTP 550: no such user".to_owned())
    );
    assert_eq!(
        after_smtp_error(Some(599), "x"),
        Outcome::Reject("SMTP 599: x".to_owned())
    );
    assert_eq!(
        after_smtp_error(Some(600), "x"),
        Outcome::Retry("SMTP 600: x".to_owned())
    );
    assert_eq!(
        after_smtp_error(Some(499), "x"),
        Outcome::Retry("SMTP 499: x".to_owned())
    );
    assert_eq!(
        after_smtp_error(None, "refused"),
        Outcome::Retry("SMTP: refused".to_owned())
    );
}

#[test]
fn the_payload_round_trips_and_defaults_the_optional_fields() {
    let parsed: OutgoingMail =
        serde_json::from_str(r#"{"to": ["max@example.org"], "subject": "Ihre Anfrage", "text": "Guten Tag"}"#).unwrap();
    assert_eq!(parsed, mail());
    let mut replied = mail();
    replied.auto = Auto::Replied;
    let json = serde_json::to_value(&replied).unwrap();
    assert_eq!(json["auto"], "replied");
    assert_eq!(serde_json::from_value::<OutgoingMail>(json).unwrap(), replied);
    assert!(serde_json::from_str::<OutgoingMail>(r#"{"to": ["bad"], "subject": "s", "text": ""}"#).is_err());
}

#[test]
fn auto_submitted_values() {
    assert_eq!(Auto::Generated.header(), "auto-generated");
    assert_eq!(Auto::Replied.header(), "auto-replied");
    assert_eq!(Auto::default(), Auto::Generated);
}
