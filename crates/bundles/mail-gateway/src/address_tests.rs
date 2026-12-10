use super::*;

#[test]
fn plain_addresses_are_accepted_and_the_domain_is_lower_cased() {
    for (given, stored) in [
        ("service@ulb.example", "service@ulb.example"),
        ("  Max.Muster@ULB.Example ", "Max.Muster@ulb.example"),
        ("a+tag@sub.do-main.example", "a+tag@sub.do-main.example"),
        ("o'brien@x.de", "o'brien@x.de"),
    ] {
        assert_eq!(
            Address::parse(given).map(|a| a.as_str().to_owned()),
            Ok(stored.to_owned())
        );
    }
}

#[test]
fn everything_else_is_refused() {
    let long_local = format!("{}@x.de", "a".repeat(MAX_LOCAL + 1));
    let long_all = format!("a@{}.de", "b".repeat(MAX_LEN));
    let long_label = format!("a@{}.de", "b".repeat(64));
    for bad in [
        "",
        "plain",
        "@x.de",
        "a@",
        "a@localhost",
        "a@-x.de",
        "a@x-.de",
        "a@x..de",
        "a..b@x.de",
        ".a@x.de",
        "a.@x.de",
        "\"quoted\"@x.de",
        "a b@x.de",
        "a@[127.0.0.1]",
        "a@x.de\r\nBcc: victim@y.de",
        "a\n@x.de",
        "Name <a@x.de>",
        &long_local,
        &long_all,
        &long_label,
    ] {
        assert!(Address::parse(bad).is_err(), "{bad:?} must be refused");
    }
}

#[test]
fn the_error_names_the_input_cut_to_the_maximum() {
    let long = "x".repeat(MAX_LEN * 2);
    assert_eq!(Address::parse(&long), Err(AddressError::Invalid("x".repeat(MAX_LEN))));
    assert_eq!(
        Address::parse("nope").map_err(|error| error.to_string()),
        Err("`nope` is not a mail address of the form local@domain".to_owned())
    );
}

#[test]
fn domain_and_mailbox_comparison() {
    let a = Address::parse("Service@ULB.example").unwrap();
    assert_eq!(a.domain(), "ulb.example");
    assert_eq!(a.to_string(), "Service@ulb.example");
    assert!(a.same_mailbox(&Address::parse("service@ulb.EXAMPLE").unwrap()));
    assert!(!a.same_mailbox(&Address::parse("other@ulb.example").unwrap()));
}

#[test]
fn addresses_round_trip_through_serde_and_refuse_bad_text() {
    let a: Address = serde_json::from_str("\"a@x.de\"").unwrap();
    assert_eq!(serde_json::to_string(&a).unwrap(), "\"a@x.de\"");
    assert!(serde_json::from_str::<Address>("\"a@x\"").is_err());
    assert_eq!(String::from(a), "a@x.de");
}

#[test]
fn names_lose_control_characters_and_are_cut() {
    assert_eq!(clean_name("  Max \r\n Muster\t"), Some("Max Muster".to_owned()));
    assert_eq!(clean_name("Evil\r\nBcc: x@y.de"), Some("Evil Bcc: x@y.de".to_owned()));
    assert_eq!(clean_name(" \r\n "), None);
    assert_eq!(clean_name(""), None);
    let long = format!("{} tail", "ä".repeat(MAX_NAME - 1));
    assert_eq!(clean_name(&long).map(|name| name.chars().count()), Some(MAX_NAME - 1));
    assert_eq!(
        clean_name(&"ö".repeat(MAX_NAME + 5)).map(|n| n.chars().count()),
        Some(MAX_NAME)
    );
}
