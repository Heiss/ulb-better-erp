use super::*;

fn directives(policy: &str) -> Vec<(String, String)> {
    policy
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (name, value) = part.split_once(' ').unwrap_or((part, ""));
            (name.to_owned(), value.to_owned())
        })
        .collect()
}

fn directive(policy: &str, name: &str) -> Option<String> {
    directives(policy)
        .into_iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

#[test]
fn built_assets_get_the_strict_policy() {
    let policy = policy(false, None);
    for (name, value) in [
        ("default-src", "'self'"),
        ("script-src", "'self'"),
        ("style-src", "'self'"),
        ("img-src", "'self' data:"),
        ("font-src", "'self'"),
        ("connect-src", "'self'"),
        ("form-action", "'self'"),
        ("frame-ancestors", "'self'"),
        ("base-uri", "'self'"),
        ("object-src", "'none'"),
        ("report-uri", REPORT_PATH),
    ] {
        assert_eq!(directive(&policy, name).as_deref(), Some(value), "{name} in {policy}");
    }
    assert_eq!(directives(&policy).len(), 11, "{policy}");
    // `report-to` would make Chromium skip `report-uri` (see REPORT_PATH).
    assert_eq!(directive(&policy, "report-to"), None);
}

#[test]
fn no_directive_allows_inline_or_eval() {
    for policy in [policy(false, None), policy(false, Some("wss://live.example.test:443"))] {
        for word in ["unsafe-inline", "unsafe-eval", "unsafe-hashes", "*", "http:", "https:"] {
            assert!(
                !policy
                    .split([' ', ';'])
                    .any(|token| token.trim_matches('\'') == word.trim_matches('\'')),
                "{word} in {policy}"
            );
        }
    }
}

#[test]
fn the_live_server_is_the_only_extra_connection() {
    let policy = policy(false, Some("wss://live.example.test:443"));
    assert_eq!(
        directive(&policy, "connect-src").as_deref(),
        Some("'self' wss://live.example.test:443")
    );
    assert_eq!(directive(&policy, "script-src").as_deref(), Some("'self'"));
}

#[test]
fn the_dev_server_keeps_only_the_script_free_directives() {
    assert_eq!(policy(true, Some("ws://localhost:8080")), DEV_POLICY);
    assert_eq!(directive(DEV_POLICY, "script-src"), None);
    assert_eq!(directive(DEV_POLICY, "object-src").as_deref(), Some("'none'"));
}

#[test]
fn the_live_origin_follows_the_client_settings() {
    assert_eq!(live_origin("", "https", "live.example.test", 443), Ok(None));
    assert_eq!(live_origin("  ", "https", "live.example.test", 443), Ok(None));
    assert_eq!(
        live_origin("key", "https", "live.example.test", 443),
        Ok(Some("wss://live.example.test:443".to_owned()))
    );
    assert_eq!(
        live_origin("key", "http", "127.0.0.1", 8080),
        Ok(Some("ws://127.0.0.1:8080".to_owned()))
    );
    assert_eq!(
        live_origin("key", "ftp", "live.example.test", 21),
        Err(LiveOriginError::Scheme("ftp".to_owned()))
    );
}

#[test]
fn a_host_cannot_add_directives_or_sources() {
    for host in ["", "a b", "a;script-src *", "*", "a:1", "[::1]", "a/b", "ä.test"] {
        let error = live_origin("key", "http", host, 80).unwrap_err();
        assert_eq!(error, LiveOriginError::Host(host.to_owned()));
        assert!(error.to_string().contains("REVERB_HOST"), "{error}");
    }
    assert!(
        LiveOriginError::Scheme("x".to_owned())
            .to_string()
            .contains("REVERB_SCHEME `x`")
    );
    assert!(live_origin("key", "http", "a-b.c1", 80).is_ok());
}

#[test]
fn a_logged_report_is_short_and_one_line() {
    assert_eq!(loggable("a\nb\r\tc", 10), "a b  c");
    assert_eq!(loggable("abcdef", 3), "abc…");
    assert_eq!(loggable("abc", 3), "abc");
    assert_eq!(loggable("", 3), "");
}

#[test]
fn only_a_local_dev_server_relaxes_the_policy() {
    assert!(dev_server("local", true));
    assert!(!dev_server("local", false));
    for env in ["production", "testing", "demo", ""] {
        assert!(!dev_server(env, true), "{env}");
    }
}

#[test]
fn the_report_path_is_reached_before_the_second_factor() {
    use ulb_core::zone::PathKind;
    assert_eq!(PathKind::of(REPORT_PATH), PathKind::SignIn);
}
