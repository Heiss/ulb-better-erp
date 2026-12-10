use super::*;

fn own() -> Vec<Address> {
    vec![Address::parse("service@ulb.example").unwrap()]
}

fn parse_str(raw: &str) -> Result<InboundMail, InboundError> {
    parse(raw.as_bytes(), &Limits::DEFAULT, &own())
}

const PLAIN: &str = "From: \"Max Muster\" <max@example.org>\r\n\
To: service@ulb.example, Other <other@ULB.example>\r\n\
Cc: boss@example.org, not-an-address\r\n\
Subject: =?utf-8?q?Drucker_im_Lesesaal_kaputt?=\r\n\
Date: Thu, 10 Dec 2026 07:15:00 +0100\r\n\
Message-ID: <abc-1@example.org>\r\n\
In-Reply-To: <prev@ulb.example>\r\n\
References: <first@ulb.example> <prev@ulb.example>\r\n\
\r\n\
Guten Tag,\r\nder Drucker druckt nicht.\r\n";

fn addresses(list: &[&str]) -> Vec<Address> {
    list.iter().map(|text| Address::parse(text).unwrap()).collect()
}

#[test]
fn a_plain_mail_gives_every_field() {
    let max = Address::parse("max@example.org").unwrap();
    let expected = InboundMail {
        message_id: "abc-1@example.org".to_owned(),
        from: max.clone(),
        from_name: Some("Max Muster".to_owned()),
        reply_to: max,
        to: addresses(&["service@ulb.example", "other@ulb.example"]),
        cc: addresses(&["boss@example.org"]),
        subject: "Drucker im Lesesaal kaputt".to_owned(),
        text: "Guten Tag,\r\nder Drucker druckt nicht.\r\n".to_owned(),
        html: None,
        cut: false,
        in_reply_to: Some("prev@ulb.example".to_owned()),
        references: vec!["first@ulb.example".to_owned(), "prev@ulb.example".to_owned()],
        sent_at: Some(1_796_883_300),
        automatic: None,
        attachments: Vec::new(),
    };
    assert_eq!(parse_str(PLAIN), Ok(expected));
}

#[test]
fn reply_to_wins_over_the_sender() {
    let raw = PLAIN.replace("Subject:", "Reply-To: Team <team@example.org>\r\nSubject:");
    assert_eq!(parse_str(&raw).unwrap().reply_to.as_str(), "team@example.org");
}

const MULTIPART: &str = "From: max@example.org\r\n\
To: service@ulb.example\r\n\
Subject: Mit Anhang\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\
\r\n\
--b\r\n\
Content-Type: multipart/alternative; boundary=\"a\"\r\n\
\r\n\
--a\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Hallo Welt\r\n\
--a\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Hallo <b>Welt</b></p>\r\n\
--a--\r\n\
--b\r\n\
Content-Type: application/PDF; name=\"../../etc/Rechnung.pdf\"\r\n\
Content-Disposition: attachment; filename=\"../../etc/Rechnung.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0x\r\n\
--b\r\n\
Content-Type: application/octet-stream\r\n\
Content-Disposition: attachment\r\n\
\r\n\
raw\r\n\
--b\r\n\
Content-Type: message/rfc822\r\n\
Content-Disposition: attachment\r\n\
\r\n\
From: x@example.org\r\nSubject: Weitergeleitet\r\n\r\nInnen\r\n\
--b--\r\n";

#[test]
fn attachments_text_and_html_are_taken_apart() {
    let mail = parse_str(MULTIPART).unwrap();
    assert_eq!(
        mail.message_id.len(),
        "sha256-".len() + 32 + "@no-message-id.invalid".len()
    );
    assert!(mail.message_id.starts_with("sha256-"));
    assert_eq!(
        mail,
        parse_str(MULTIPART).unwrap(),
        "the stable ID is the same each time"
    );
    assert_eq!(mail.text.trim_end(), "Hallo Welt");
    assert_eq!(
        mail.html.as_deref().map(str::trim_end),
        Some("<p>Hallo <b>Welt</b></p>")
    );
    let names: Vec<(&str, &str)> = mail
        .attachments
        .iter()
        .map(|a| (a.name.as_str(), a.content_type.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("Rechnung.pdf", "application/pdf"),
            ("anhang-2", "application/octet-stream"),
            ("nachricht-3.eml", "message/rfc822"),
        ]
    );
    assert_eq!(mail.attachments[0].content, b"%PDF-1");
    assert_eq!(mail.sent_at, None);
}

#[test]
fn an_html_only_mail_gets_a_text_body() {
    let raw = "From: max@example.org\r\nContent-Type: text/html\r\n\r\n<p>Nur <i>HTML</i></p>\r\n";
    let mail = parse_str(raw).unwrap();
    assert!(mail.text.contains("Nur HTML"), "{:?}", mail.text);
    assert!(mail.html.is_some());
    assert_eq!(mail.subject, "");
    assert_eq!(mail.to, Vec::<Address>::new());
}

#[test]
fn bodies_are_cut_at_the_limit() {
    let limits = Limits {
        max_body: 10,
        ..Limits::DEFAULT
    };
    let raw = "From: max@example.org\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nÄÄÄÄÄÄÄÄ\r\n";
    let mail = parse(raw.as_bytes(), &limits, &[]).unwrap();
    assert_eq!(mail.text, "ÄÄÄÄÄ");
    assert!(mail.cut);
    let html = "From: max@example.org\r\nContent-Type: text/html\r\n\r\n<p>0123456789abc</p>";
    let mail = parse(
        html.as_bytes(),
        &Limits {
            max_body: 1000,
            ..Limits::DEFAULT
        },
        &[],
    )
    .unwrap();
    assert!(!mail.cut);
    let mail = parse(
        html.as_bytes(),
        &Limits {
            max_body: 14,
            ..Limits::DEFAULT
        },
        &[],
    )
    .unwrap();
    assert!(mail.cut);
    assert_eq!(mail.html.as_deref(), Some("<p>0123456789a"));
}

#[test]
fn the_limits_refuse_large_mails_and_many_attachments() {
    let small = Limits {
        max_bytes: 20,
        ..Limits::DEFAULT
    };
    assert_eq!(
        parse(PLAIN.as_bytes(), &small, &[]),
        Err(InboundError::TooLarge(PLAIN.len()))
    );
    let exact = Limits {
        max_bytes: PLAIN.len(),
        ..Limits::DEFAULT
    };
    assert!(parse(PLAIN.as_bytes(), &exact, &[]).is_ok());
    let two = Limits {
        max_attachments: 2,
        ..Limits::DEFAULT
    };
    assert_eq!(
        parse(MULTIPART.as_bytes(), &two, &[]),
        Err(InboundError::TooManyAttachments(3))
    );
    let three = Limits {
        max_attachments: 3,
        ..Limits::DEFAULT
    };
    assert!(parse(MULTIPART.as_bytes(), &three, &[]).is_ok());
}

#[test]
fn a_mail_needs_headers_and_a_sender_to_answer() {
    assert_eq!(parse_str(""), Err(InboundError::NotAMail));
    assert_eq!(parse_str("just text without headers"), Err(InboundError::NotAMail));
    assert_eq!(parse_str("Subject: x\r\n\r\nbody"), Err(InboundError::NoSender));
    assert_eq!(parse_str("From: nobody\r\n\r\nbody"), Err(InboundError::NoSender));
    assert_eq!(
        InboundError::TooLarge(5).to_string(),
        "the mail has 5 bytes, more than the limit"
    );
}

#[test]
fn bad_header_ids_are_dropped() {
    let raw =
        "From: max@example.org\r\nMessage-ID: no-at\r\nIn-Reply-To: also bad\r\nReferences: <ok@x> <bad>\r\n\r\nx";
    let mail = parse_str(raw).unwrap();
    assert!(mail.message_id.starts_with("sha256-"));
    assert_eq!(mail.in_reply_to, None);
    assert_eq!(mail.references, ["ok@x"]);
}

fn reason(extra: &str) -> Option<String> {
    let raw = format!("From: max@example.org\r\n{extra}Subject: s\r\n\r\nx");
    parse_str(&raw).unwrap().automatic
}

#[test]
fn robot_mails_are_marked_so_nobody_answers_them() {
    let cases: &[(&str, Option<&str>)] = &[
        ("", None),
        ("Auto-Submitted: no\r\n", None),
        ("Auto-Submitted: NO\r\n", None),
        ("Auto-Submitted: auto-replied\r\n", Some("Auto-Submitted: auto-replied")),
        ("Precedence: bulk\r\n", Some("Precedence: bulk")),
        ("Precedence: JUNK\r\n", Some("Precedence: JUNK")),
        ("Precedence: list\r\n", Some("Precedence: list")),
        ("Precedence: first-class\r\n", None),
        ("List-Id: <news.example.org>\r\n", Some("List-Id: mailing list")),
        ("Return-Path: < >\r\n", Some("Return-Path: <> (bounce)")),
        ("Return-Path: <max@example.org>\r\n", None),
        (
            "X-Auto-Response-Suppress: DR, OOF\r\n",
            Some("X-Auto-Response-Suppress: DR, OOF"),
        ),
        (
            "X-Auto-Response-Suppress: All\r\n",
            Some("X-Auto-Response-Suppress: All"),
        ),
        (
            "X-Auto-Response-Suppress: AutoReply\r\n",
            Some("X-Auto-Response-Suppress: AutoReply"),
        ),
        ("X-Auto-Response-Suppress: RN\r\n", None),
    ];
    for (header, expected) in cases {
        assert_eq!(reason(header).as_deref(), *expected, "{header:?}");
    }
}

#[test]
fn the_platforms_own_mail_coming_back_is_marked() {
    let raw = "From: SERVICE@ulb.example\r\n\r\nx";
    assert_eq!(
        parse_str(raw).unwrap().automatic,
        Some("sent by the platform's own address SERVICE@ulb.example".to_owned())
    );
    assert_eq!(parse(raw.as_bytes(), &Limits::DEFAULT, &[]).unwrap().automatic, None);
}

#[test]
fn cutting_keeps_whole_characters() {
    assert_eq!(cut("abc", 3), ("abc".to_owned(), false));
    assert_eq!(cut("abcd", 3), ("abc".to_owned(), true));
    assert_eq!(cut("äb", 1), (String::new(), true));
    assert_eq!(cut("aä", 2), ("a".to_owned(), true));
}

#[test]
fn file_names_lose_paths_and_control_characters() {
    assert_eq!(clean_file_name(Some("C:\\Users\\x\\Bericht.docx"), "f"), "Bericht.docx");
    assert_eq!(clean_file_name(Some("../a\r\nb.txt"), "f"), "ab.txt");
    assert_eq!(clean_file_name(Some(" .. "), "f"), "f");
    assert_eq!(clean_file_name(Some("."), "f"), "f");
    assert_eq!(clean_file_name(Some("dir/"), "f"), "f");
    assert_eq!(clean_file_name(None, "fallback"), "fallback");
    assert_eq!(clean_file_name(Some(&"x".repeat(300)), "f").len(), 255);
}

#[test]
fn subjects_become_one_line() {
    assert_eq!(clean_subject(" a \r\n\t b "), "a b");
    assert_eq!(clean_subject(&"y".repeat(1200)).len(), 998);
}
