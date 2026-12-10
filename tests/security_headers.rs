//! Every response carries the security headers (#267): pages, redirects,
//! errors, static files, every registered command over
//! REST, every registered view prefix and the MCP endpoint. The commands and
//! views are walked from the registry, so a bundle that registers itself
//! later is covered without a change here. The header rules themselves are
//! unit tests in `src/http/middleware/headers.rs`; the debug
//! refusal in `src/config/production.rs`.

use app::http::middleware::{CSP, HEADERS, HSTS};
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

/// The fixed headers plus the strict policy (no Vite dev server runs in
/// the tests, no live server is set up) and its report endpoint.
fn expected(policy: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut expected = HEADERS.to_vec();
    expected.push((CSP, policy));
    expected
}

fn strict() -> &'static str {
    Box::leak(app::http::csp::policy(false, None).into_boxed_str())
}

#[laravel::test]
async fn every_response_carries_the_security_headers(app: Application) {
    let checked = walk(&app, &expected(strict())).await;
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
    let mut expected = expected(strict());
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

fn with_live_server() -> Application {
    app::testing::configure()
        .with_env("REVERB_APP_KEY", "live-key")
        .with_env("REVERB_SCHEME", "https")
        .with_env("REVERB_HOST", "live.example.test")
        .with_env("REVERB_PORT", "443")
        .create()
}

/// The browser may open a socket to the live server, and only to it (#272).
#[laravel::test(app = with_live_server)]
async fn the_policy_allows_the_live_server(app: Application) {
    let policy = app::http::csp::policy(false, Some("wss://live.example.test:443"));
    assert!(
        policy.contains("connect-src 'self' wss://live.example.test:443;"),
        "{policy}"
    );
    let leaked: &'static str = Box::leak(policy.into_boxed_str());
    walk(&app, &expected(leaked)).await;
}

#[test]
#[should_panic(expected = "REVERB_HOST `live.example.test;script-src *` must be a host name")]
fn a_live_host_that_would_widen_the_policy_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("REVERB_APP_KEY", "live-key")
        .with_env("REVERB_HOST", "live.example.test;script-src *")
        .create();
}

fn report() -> serde_json::Value {
    serde_json::json!({ "csp-report": {
        "document-uri": "http://localhost/login",
        "violated-directive": "script-src",
        "blocked-uri": "inline",
    } })
}

/// A browser posts reports without a session or token; the endpoint logs
/// them and answers `204` (#272).
#[laravel::test]
async fn violation_reports_are_taken_without_a_session(app: Application) {
    let response = app.post("/csp-reports").json(report()).await;
    assert_eq!(response.status(), 204, "{}", response.text());
    // Global middleware ahead of the web group: no session is started.
    assert_eq!(response.header("set-cookie"), None);
    let response = app
        .post("/csp-reports")
        .header("content-type", "application/csp-report")
        .body("{\"csp-report\":{\"blocked-uri\":\"eval\"}}")
        .await;
    assert_eq!(response.status(), 204, "{}", response.text());
    // Only POST: nothing to read back.
    assert_eq!(app.get("/csp-reports").await.status(), 404);
}

/// Anyone can post here: a large body is refused unread, and an address
/// gets a few reports a minute, so the log cannot be flooded (#272).
#[laravel::test]
async fn reports_are_capped_in_size_and_number(app: Application) {
    use app::http::handlers::csp_reports::{MAX_BODY, PER_MINUTE};
    let big = "x".repeat(MAX_BODY + 1);
    let response = app
        .post("/csp-reports")
        .header("content-type", "application/csp-report")
        .body(big)
        .await;
    assert_eq!(response.status(), 413);
    // Up to the cap, a body is read and logged.
    let padded = format!("{{\"csp-report\":{{}},\"pad\":\"{}\"}}", "x".repeat(MAX_BODY - 27));
    assert_eq!(padded.len(), MAX_BODY - 1);
    let response = app
        .post("/csp-reports")
        .header("content-type", "application/csp-report")
        .body(padded)
        .await;
    assert_eq!(response.status(), 204);
    for _ in 2..PER_MINUTE {
        assert_eq!(app.post("/csp-reports").json(report()).await.status(), 204);
    }
    assert_eq!(app.post("/csp-reports").json(report()).await.status(), 429);
}
