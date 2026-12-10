//! Security headers on every response (#267, production readiness review
//! 2026-12-10).
//!
//! The framework's global `SecurityHeaders` already sends
//! `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`.
//! [`security_headers`] adds the rest of [`HEADERS`], and
//! `Strict-Transport-Security` when `APP_URL` is https. It is global
//! middleware, so pages, `/api`, `/mcp`, errors, static files and `/up`
//! carry the headers alike. A header the response already set wins.
//!
//! The Content-Security-Policy comes from [`crate::http::csp`] (#272): strict
//! for built assets, relaxed while the Vite dev server runs, with its
//! violation reports going to [`crate::http::handlers::csp_reports`].

use crate::http::csp;
use laravel::http::header::HeaderName;
use laravel::http::{HeaderValue, Next, Request, Response, middleware};

use crate::config::live::LiveServer;

/// The fixed headers every response carries, whatever the scheme; the
/// policy of [`content_security_policy`] comes on top.
pub const HEADERS: [(&str, &str); 2] = [
    ("referrer-policy", "same-origin"),
    (
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    ),
];

/// The name of the policy header.
pub const CSP: &str = "content-security-policy";

/// `Strict-Transport-Security`, sent only when `APP_URL` is https: a
/// browser ignores it over plain HTTP, and a loopback demo must stay
/// reachable over http. No `includeSubDomains`: other hosts of the domain
/// are not ours.
pub const HSTS: (&str, &str) = ("strict-transport-security", "max-age=31536000");

/// The headers for an application published at `app_url`.
#[must_use]
pub fn headers_for(app_url: &str) -> Vec<(&'static str, &'static str)> {
    let mut headers = HEADERS.to_vec();
    if app_url.starts_with("https://") {
        headers.push(HSTS);
    }
    headers
}

/// The policy for this application now: relaxed while a local Vite dev
/// server runs ([`csp::dev_server`]), strict otherwise, with the live
/// server's origin. The start already stopped on a live server setting
/// that cannot go into the policy (`crate::app`); here such a setting
/// allows no socket. Read per request, not cached in a static: the tests
/// run applications with different settings in one process.
#[must_use]
pub fn content_security_policy() -> String {
    let config = laravel::config();
    let live = config.section::<LiveServer>().origin().ok().flatten();
    let dev_server = csp::dev_server(config.app.env.as_str(), config.app.public_path("hot").exists());
    csp::policy(dev_server, live.as_deref())
}

/// Adds [`headers_for`] the configured `APP_URL` and the
/// [`content_security_policy`] to the response.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let policy = content_security_policy();
    let headers = response.headers_mut();
    for (name, value) in headers_for(&laravel::config().app.url) {
        headers
            .entry(HeaderName::from_static(name))
            .or_insert(HeaderValue::from_static(value));
    }
    // Built from checked parts only (`crate::http::csp`); a value that is
    // still no header value is left out rather than answered with a `500`.
    if let Ok(value) = HeaderValue::from_str(&policy) {
        headers.entry(HeaderName::from_static(CSP)).or_insert(value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsts_only_for_an_https_address() {
        assert!(headers_for("https://erp.example.test").contains(&HSTS));
        assert!(!headers_for("http://localhost:8000").contains(&HSTS));
        assert!(!headers_for("").contains(&HSTS));
    }

    #[test]
    fn every_header_is_a_valid_lower_case_name_and_value() {
        for (name, value) in headers_for("https://erp.example.test") {
            assert_eq!(name, name.to_ascii_lowercase());
            assert!(HeaderName::from_bytes(name.as_bytes()).is_ok(), "{name}");
            assert!(HeaderValue::from_str(value).is_ok(), "{value}");
        }
    }
}
