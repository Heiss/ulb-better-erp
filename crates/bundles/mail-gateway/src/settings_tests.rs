use super::*;

#[test]
fn security_values() {
    assert_eq!(Security::parse("starttls"), Ok(Security::StartTls));
    assert_eq!(Security::parse(" TLS "), Ok(Security::Tls));
    assert_eq!(Security::parse("none"), Ok(Security::Plain));
    assert_eq!(Security::parse("ssl"), Err(SettingsError::Security("ssl".to_owned())));
    assert_eq!(
        Security::parse("").map_err(|e| e.to_string()),
        Err("MAIL_GATEWAY_SMTP_SECURITY must be starttls, tls or none, not ``".to_owned())
    );
}

#[test]
fn loopback_hosts() {
    for host in ["localhost", "LOCALHOST", "127.0.0.1", "127.1.2.3", "::1", "[::1]"] {
        assert!(is_loopback(host), "{host}");
    }
    for host in [
        "mail.ulb.example",
        "10.0.0.1",
        "128.0.0.1",
        "",
        "localhost.example",
        "127.evil.example",
    ] {
        assert!(!is_loopback(host), "{host}");
    }
}

#[test]
fn no_password_in_clear_text_to_another_host() {
    assert_eq!(check_smtp("mail.ulb.example", Security::StartTls, true), Ok(()));
    assert_eq!(check_smtp("mail.ulb.example", Security::Tls, true), Ok(()));
    assert_eq!(check_smtp("mail.ulb.example", Security::Plain, false), Ok(()));
    assert_eq!(check_smtp("127.0.0.1", Security::Plain, true), Ok(()));
    assert_eq!(
        check_smtp("mail.ulb.example", Security::Plain, true),
        Err(SettingsError::PlainWithPassword("mail.ulb.example".to_owned()))
    );
}

#[test]
fn ews_urls_need_tls_except_to_this_machine() {
    for good in [
        "https://exchange.ulb.example/EWS/Exchange.asmx",
        "https://exchange.ulb.example",
        "http://127.0.0.1:8080/EWS/Exchange.asmx",
        "http://localhost/ews",
        "http://[::1]:9000/ews",
    ] {
        assert_eq!(check_ews_url(good), Ok(()), "{good}");
    }
    for bad in [
        "",
        "https://",
        "https:///path",
        "http://exchange.ulb.example/EWS",
        "http://localhost.evil.example/",
        "http://127.0.0.1@evil.example/",
        "http://user@localhost/",
        "ftp://localhost/",
        "exchange.ulb.example",
    ] {
        assert_eq!(check_ews_url(bad), Err(SettingsError::EwsUrl(bad.to_owned())), "{bad}");
    }
}
