use super::*;

fn empty() -> MailGateway {
    MailGateway {
        from: None,
        from_name: None,
        smtp_host: None,
        smtp_port: 587,
        smtp_security: "starttls".to_owned(),
        smtp_username: None,
        smtp_password: None,
        smtp_password_file: None,
        smtp_timeout: 30,
        ews_url: None,
        ews_username: None,
        ews_password: None,
        ews_password_file: None,
        mailboxes: Vec::new(),
        calendar: None,
    }
}

fn sending() -> MailGateway {
    MailGateway {
        from: Some(" service@ulb.example ".to_owned()),
        smtp_host: Some("mail.ulb.example".to_owned()),
        ..empty()
    }
}

/// A password made at run time, never a literal.
fn secret(tag: &str) -> String {
    format!("{tag}-{}", std::process::id())
}

fn set(value: &str) -> Option<String> {
    Some(value.to_owned())
}

#[test]
fn smtp_needs_host_and_sender() {
    assert_eq!(
        empty().smtp().err(),
        Some(ConfigError::Missing("MAIL_GATEWAY_SMTP_HOST"))
    );
    let blank = MailGateway {
        smtp_host: set("  "),
        ..empty()
    };
    assert_eq!(blank.smtp().err(), Some(ConfigError::Missing("MAIL_GATEWAY_SMTP_HOST")));
    let no_from = MailGateway {
        smtp_host: set("mail.ulb.example"),
        ..empty()
    };
    assert_eq!(no_from.smtp().err(), Some(ConfigError::Missing("MAIL_GATEWAY_FROM")));
    let bad_from = MailGateway {
        from: set("service"),
        ..sending()
    };
    assert!(matches!(
        bad_from.smtp(),
        Err(ConfigError::Address("MAIL_GATEWAY_FROM", _))
    ));
    assert_eq!(ConfigError::Missing("X").to_string(), "X is not set");
}

#[test]
fn smtp_settings_are_checked_and_cleaned() {
    let smtp = MailGateway {
        from_name: set("ULB\r\nService"),
        smtp_timeout: 999,
        ..sending()
    }
    .smtp()
    .unwrap();
    assert_eq!(
        (smtp.host.as_str(), smtp.port, smtp.security),
        ("mail.ulb.example", 587, Security::StartTls)
    );
    assert_eq!(smtp.from.as_str(), "service@ulb.example");
    assert_eq!(smtp.from_name.as_deref(), Some("ULB Service"));
    assert_eq!(smtp.timeout, 120);
    assert_eq!(smtp.login, None);
    let zero = MailGateway {
        smtp_timeout: 0,
        ..sending()
    }
    .smtp()
    .unwrap();
    assert_eq!(zero.timeout, 1);
    let bad = MailGateway {
        smtp_security: "ssl".to_owned(),
        ..sending()
    };
    assert_eq!(
        bad.smtp().err(),
        Some(ConfigError::Setting(SettingsError::Security("ssl".to_owned())))
    );
    let clear = MailGateway {
        smtp_security: "none".to_owned(),
        smtp_username: set("svc"),
        ..sending()
    };
    assert_eq!(
        clear.smtp().err(),
        Some(ConfigError::Setting(SettingsError::PlainWithPassword(
            "mail.ulb.example".to_owned()
        )))
    );
}

#[test]
fn a_password_file_wins_over_the_variable() {
    let path = std::env::temp_dir().join(format!("mail-gateway-pw-{}", std::process::id()));
    std::fs::write(&path, format!("{}\nsecond line\n", secret("file"))).unwrap();
    let with_file = MailGateway {
        smtp_username: set("svc"),
        smtp_password: Some(secret("variable")),
        smtp_password_file: Some(path.display().to_string()),
        ..sending()
    };
    assert_eq!(
        with_file.smtp().unwrap().login,
        Some(("svc".to_owned(), secret("file")))
    );
    let variable = MailGateway {
        smtp_password_file: None,
        ..with_file.clone()
    };
    assert_eq!(
        variable.smtp().unwrap().login,
        Some(("svc".to_owned(), secret("variable")))
    );
    let no_password = MailGateway {
        smtp_password: None,
        ..variable
    };
    assert_eq!(
        no_password.smtp().unwrap().login,
        Some(("svc".to_owned(), String::new()))
    );
    std::fs::remove_file(&path).unwrap();
    assert!(matches!(
        with_file.smtp(),
        Err(ConfigError::File("MAIL_GATEWAY_SMTP_PASSWORD_FILE", _))
    ));
}

#[test]
fn ews_is_optional_but_checked_when_set() {
    assert_eq!(empty().ews().unwrap().map(|ews| ews.url), None);
    let plain = MailGateway {
        ews_url: set("http://exchange.ulb.example/EWS"),
        ..empty()
    };
    assert!(matches!(
        plain.ews(),
        Err(ConfigError::Setting(SettingsError::EwsUrl(_)))
    ));
    let no_boxes = MailGateway {
        ews_url: set("https://exchange.ulb.example/EWS"),
        mailboxes: vec![" ".to_owned()],
        ..empty()
    };
    assert_eq!(
        no_boxes.ews().err(),
        Some(ConfigError::Missing("MAIL_GATEWAY_MAILBOXES"))
    );
    let bad_box = MailGateway {
        mailboxes: vec!["it".to_owned()],
        ..no_boxes.clone()
    };
    assert!(matches!(
        bad_box.ews(),
        Err(ConfigError::Address("MAIL_GATEWAY_MAILBOXES", _))
    ));
    let ews = MailGateway {
        mailboxes: vec!["it@ulb.example".to_owned()],
        ews_username: set("svc"),
        ews_password: Some(secret("ews")),
        ..no_boxes
    }
    .ews()
    .unwrap()
    .unwrap();
    assert_eq!(
        ews.mailboxes.iter().map(Address::as_str).collect::<Vec<_>>(),
        ["it@ulb.example"]
    );
    assert_eq!(ews.login, Some(("svc".to_owned(), secret("ews"))));
}

#[test]
fn own_addresses_are_the_sender_and_the_mailboxes() {
    let gateway = MailGateway {
        mailboxes: vec!["it@ulb.example".to_owned(), "bad".to_owned()],
        ..sending()
    };
    let own: Vec<String> = gateway.own_addresses().iter().map(ToString::to_string).collect();
    assert_eq!(own, ["service@ulb.example", "it@ulb.example"]);
    assert_eq!(empty().own_addresses(), Vec::new());
}

#[test]
fn the_calendar_needs_an_endpoint_and_a_function_account() {
    assert_eq!(
        empty().calendar().err(),
        Some(ConfigError::Missing("MAIL_GATEWAY_EWS_URL"))
    );
    let endpoint = MailGateway {
        ews_url: set("https://exchange.ulb.example/EWS/Exchange.asmx"),
        ..empty()
    };
    assert_eq!(
        endpoint.calendar().err(),
        Some(ConfigError::Missing("MAIL_GATEWAY_CALENDAR"))
    );
    let wrong = MailGateway {
        calendar: set("no address"),
        ..endpoint.clone()
    };
    assert!(matches!(
        wrong.calendar().err(),
        Some(ConfigError::Address("MAIL_GATEWAY_CALENDAR", _))
    ));
    let clear = MailGateway {
        ews_url: set("http://exchange.ulb.example/EWS/Exchange.asmx"),
        calendar: set("termine@ulb.example"),
        ..empty()
    };
    assert!(matches!(clear.calendar().err(), Some(ConfigError::Setting(_))));
    let password = secret("ews");
    let fine = MailGateway {
        calendar: set(" termine@ulb.example "),
        ews_username: set("svc"),
        ews_password: Some(password.clone()),
        ..endpoint
    };
    let calendar = fine.calendar().expect("calendar");
    assert_eq!(calendar.mailbox.as_str(), "termine@ulb.example");
    assert_eq!(calendar.login, Some(("svc".to_owned(), password)));
    let ews = calendar.endpoint();
    assert_eq!(
        (ews.url.as_str(), ews.mailboxes.len()),
        ("https://exchange.ulb.example/EWS/Exchange.asmx", 1)
    );
    // Reading mailboxes is not needed for the calendar.
    assert_eq!(fine.ews().err(), Some(ConfigError::Missing("MAIL_GATEWAY_MAILBOXES")));
}
