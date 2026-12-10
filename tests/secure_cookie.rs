//! The production start is refused when the session cookie would not be
//! `Secure` on a public host (#204); the rule's cases are unit tests in
//! `crates/core/src/secure_cookie_tests.rs`.

use laravel::testing::prelude::*;

/// A production application without `refresh_database`, which refuses to
/// run outside `testing`; the start checks run before any database access.
fn production(url: &str) -> laravel::foundation::ApplicationBuilder {
    app::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "production"),
        ("APP_DEBUG", "false"),
        ("APP_URL", url),
        ("AUTH_LOCAL_ACCOUNTS", "false"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("OTEL_SDK_DISABLED", "true"),
        ("SESSION_DRIVER", "memory"),
    ])
}

#[test]
#[should_panic(expected = "set APP_URL to an https:// address or SESSION_SECURE_COOKIE=true")]
fn production_on_a_public_http_address_stops_the_start() {
    let _app = production("http://erp.example.test").create();
}

#[test]
#[should_panic(expected = "SESSION_SECURE_COOKIE=true")]
fn an_explicitly_insecure_cookie_stops_the_production_start() {
    let _app = production("https://erp.example.test")
        .with_env("SESSION_SECURE_COOKIE", "false")
        .create();
}

fn production_on_https() -> Application {
    production("https://erp.example.test").create()
}

#[laravel::test(app = production_on_https)]
async fn production_on_https_starts_with_a_secure_cookie(app: Application) {
    let response = app.get("/login").await;
    response.assert_ok();
    let cookies: Vec<String> = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|value| value.to_str().expect("ascii").to_owned())
        .collect();
    assert!(!cookies.is_empty(), "no cookies");
    assert!(cookies.iter().all(|cookie| cookie.contains("; Secure")), "{cookies:?}");
}

#[test]
fn production_on_loopback_http_still_starts() {
    let _app = production("http://localhost:8000").create();
}

#[test]
fn production_on_public_http_with_secure_cookie_starts() {
    let _app = production("http://erp.example.test")
        .with_env("SESSION_SECURE_COOKIE", "true")
        .create();
}
