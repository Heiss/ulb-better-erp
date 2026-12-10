//! Every response carries the security headers (#267): pages, redirects,
//! errors, static files, every registered command over
//! REST, every registered view prefix and the MCP endpoint. The commands and
//! views are walked from the registry, so a bundle that registers itself
//! later is covered without a change here. The header rules themselves are
//! unit tests in `src/http/middleware/headers.rs`; the debug
//! refusal in `src/config/production.rs`.

use app::http::middleware::{HEADERS, HSTS};
use app::registry;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// Fills every `{param}` of a path with `1`.
fn filled(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        out.push('1');
        rest = after.split_once('}').map_or("", |(_, tail)| tail);
    }
    out.push_str(rest);
    out
}

fn assert_headers(what: &str, response: &TestResponse, expected: &[(&str, &str)]) {
    for (name, value) in expected {
        assert_eq!(response.header(name), Some(*value), "{what}: header {name}");
    }
    // The framework's own pair stays.
    assert_eq!(response.header("x-content-type-options"), Some("nosniff"), "{what}");
    assert!(response.header("x-frame-options").is_some(), "{what}: x-frame-options");
}

/// Every kind of response the application gives, guest requests only:
/// what a guest gets back is where a forgotten header would hurt first.
async fn walk(app: &Application, expected: &[(&str, &str)]) -> usize {
    let mut checked = 0;
    let fixed = [
        ("GET", "/login".to_owned()),
        ("GET", "/".to_owned()),
        ("GET", "/no-such-page".to_owned()),
        ("GET", "/favicon.ico".to_owned()),
        ("GET", "/mcp".to_owned()),
        ("POST", "/mcp".to_owned()),
        ("DELETE", "/login".to_owned()),
    ];
    let commands = registry::commands()
        .into_iter()
        .map(|command| (command.method.as_str(), format!("/api/{}", filled(command.path))));
    let views = registry::views().into_iter().map(|views| ("GET", filled(views.prefix)));
    for (method, path) in fixed.into_iter().chain(commands).chain(views) {
        let response = match method {
            "GET" => app.get(&path).await,
            "POST" => app.post(&path).json(serde_json::json!({})).await,
            "PUT" => app.put(&path).json(serde_json::json!({})).await,
            "PATCH" => app.patch(&path).json(serde_json::json!({})).await,
            "DELETE" => app.delete(&path).await,
            other => panic!("unexpected method {other}"),
        };
        assert_headers(&format!("{method} {path} ({})", response.status()), &response, expected);
        checked += 1;
    }
    checked
}

#[laravel::test]
async fn every_response_carries_the_security_headers(app: Application) {
    let checked = walk(&app, &HEADERS).await;
    assert!(checked >= 7 + registry::commands().len(), "walked {checked}");
    // The framework answers the health check before any middleware runs
    // (it is polled by load balancers). It stays a fixed page without a
    // form or script, so framing or sniffing it gains an attacker nothing.
    let health = app.get("/up").await;
    health.assert_ok();
    let body = health.text();
    assert!(!body.contains("<form") && !body.contains("<script"), "/up: {body}");
    // `APP_URL` of the tests is http: no HSTS.
    assert_eq!(app.get("/login").await.header(HSTS.0), None);
}

fn on_https() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://erp.example.test")
        .create()
}

#[laravel::test(app = on_https)]
async fn an_https_application_also_sends_hsts(app: Application) {
    let mut expected = HEADERS.to_vec();
    expected.push(HSTS);
    walk(&app, &expected).await;
}

#[test]
#[should_panic(expected = "APP_DEBUG=true is allowed only with APP_ENV local, testing, not `production`")]
fn debug_in_production_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("APP_ENV", "production")
        .with_env("APP_DEBUG", "true")
        .with_env("AUTH_LOCAL_ACCOUNTS", "false")
        .create();
}
