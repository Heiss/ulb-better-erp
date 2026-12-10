use super::*;

#[test]
fn the_shipped_templates_are_consistent() {
    assert_eq!(check(TEMPLATES), Vec::<String>::new());
}

#[test]
fn the_shipped_templates_are_german() {
    // KAD-08: every template greets and closes in German.
    for template in TEMPLATES {
        assert!(template.body.starts_with("Guten Tag,"), "{}", template.key);
        assert!(template.body.contains("Mit freundlichen Grüßen"), "{}", template.key);
    }
}

#[test]
fn rendering_fills_every_placeholder() {
    let template = template("request_received").unwrap();
    let (subject, body) = render(
        template,
        &[
            ("subject", "Drucker"),
            ("reference", "TKT-7"),
            ("sender", "Ihr IT-Service"),
        ],
    )
    .unwrap();
    assert_eq!(subject, "Ihre Anfrage ist eingegangen: Drucker");
    assert!(body.contains("unter der Nummer TKT-7 erfasst"));
    assert!(body.ends_with("Ihr IT-Service\n"));
    assert_eq!(placeholders_in(&body), Vec::<&str>::new());
    assert_eq!(template.auto, Auto::Replied);
}

#[test]
fn values_lose_line_breaks_in_the_subject_only() {
    let template = template("request_received").unwrap();
    let (subject, body) = render(
        template,
        &[
            ("subject", "a\r\nBcc: x@y.de"),
            ("reference", "R"),
            ("sender", "Zeile 1\nZeile 2"),
        ],
    )
    .unwrap();
    assert_eq!(subject, "Ihre Anfrage ist eingegangen: a  Bcc: x@y.de");
    assert!(body.contains("Zeile 1\nZeile 2"));
}

#[test]
fn missing_unknown_and_extra_values_fail() {
    assert_eq!(template("nope"), Err(TemplateError::Unknown("nope".to_owned())));
    let test_mail = template("test_mail").unwrap();
    assert_eq!(
        render(test_mail, &[("sender", "S")]),
        Err(TemplateError::Missing("test_mail", "requested_by"))
    );
    assert_eq!(
        render(test_mail, &[("sender", "S"), ("requested_by", "R"), ("typo", "x")]),
        Err(TemplateError::Extra("test_mail", "typo".to_owned()))
    );
    assert_eq!(
        TemplateError::Missing("a", "b").to_string(),
        "mail template `a` needs a value for `b`"
    );
}

#[test]
fn placeholders_are_lower_snake_names_in_braces() {
    assert_eq!(placeholders_in("{a} {b_c} {Big} {} {x-y} {a}"), vec!["a", "b_c", "a"]);
    assert_eq!(placeholders_in("open { only"), Vec::<&str>::new());
    assert_eq!(placeholders_in("{a}{b}"), vec!["a", "b"]);
}

#[test]
fn the_check_finds_every_kind_of_problem() {
    let broken = [
        Template {
            key: "b_mail",
            subject: "{x}",
            body: "",
            placeholders: &["y"],
            auto: Auto::Generated,
        },
        Template {
            key: "a-mail",
            subject: "",
            body: "",
            placeholders: &[],
            auto: Auto::Generated,
        },
        Template {
            key: "a-mail",
            subject: "",
            body: "",
            placeholders: &[],
            auto: Auto::Generated,
        },
    ];
    assert_eq!(
        check(&broken),
        vec![
            "templates `b_mail` and `a-mail` are not sorted or repeat".to_owned(),
            "templates `a-mail` and `a-mail` are not sorted or repeat".to_owned(),
            "template `b_mail` uses `x` without declaring it".to_owned(),
            "template `b_mail` declares `y` but does not use it".to_owned(),
            "template key `a-mail` is not snake case".to_owned(),
            "template key `a-mail` is not snake case".to_owned(),
        ]
    );
    let empty = [Template {
        key: "",
        subject: "",
        body: "",
        placeholders: &[],
        auto: Auto::Generated,
    }];
    assert_eq!(check(&empty), vec!["template key `` is not snake case".to_owned()]);
}
