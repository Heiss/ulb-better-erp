use super::*;

const PUBLIC: &str = "http://erp.example.test";

#[test]
fn production_with_an_insecure_cookie_on_a_public_host_is_refused() {
    let error = check("production", false, PUBLIC).expect_err("refused");
    assert!(error.contains("APP_URL `http://erp.example.test`"), "{error}");
    assert!(error.contains("SESSION_SECURE_COOKIE=true"), "{error}");
}

#[test]
fn a_secure_cookie_is_allowed_in_production() {
    assert_eq!(check("production", true, PUBLIC), Ok(()));
    assert_eq!(check("production", true, "https://erp.example.test"), Ok(()));
}

#[test]
fn other_environments_are_unchanged() {
    for env in ["demo", "testing", "local", "Production", ""] {
        assert_eq!(check(env, false, PUBLIC), Ok(()), "{env}");
    }
}

#[test]
fn loopback_hosts_are_allowed_in_production() {
    for url in [
        "http://localhost:8000",
        "http://LOCALHOST",
        "http://127.0.0.1:8000/",
        "http://[::1]:8000",
        "http://[::1]",
        "http://user:pw@localhost:8000/path?q=1",
        "http://localhost#top",
    ] {
        assert!(is_loopback(url), "{url}");
        assert_eq!(check("production", false, url), Ok(()), "{url}");
    }
}

#[test]
fn hosts_that_only_look_like_loopback_are_refused() {
    for url in [
        "http://localhost.example.test",
        "http://127.0.0.2",
        "http://evil.test/localhost",
        "http://localhost@evil.test",
        "http://evil.test?localhost",
        "http://[::2]:8000",
        "http://[::1",
        "localhost:8000",
        "http://",
        "",
    ] {
        assert!(!is_loopback(url), "{url}");
        assert!(check("production", false, url).is_err(), "{url}");
    }
}
