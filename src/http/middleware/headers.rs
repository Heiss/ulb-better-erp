//! Security headers on every response (#267, production readiness review
//! 2026-12-10).
//!
//! The framework's global `SecurityHeaders` already sends
//! `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`.
//! [`security_headers`] adds the rest of [`HEADERS`], and
//! `Strict-Transport-Security` when `APP_URL` is https. It is global
//! middleware, so pages, `/api`, `/mcp`, errors, static files and `/up`
//! carry the headers alike. A header the response already set wins.

use laravel::http::header::HeaderName;
use laravel::http::{HeaderValue, Next, Request, Response, middleware};

/// The headers every response carries, whatever the scheme. A strict
/// `script-src` follows with #272.
pub const HEADERS: [(&str, &str); 3] = [
    ("referrer-policy", "same-origin"),
    (
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    ),
    (
        "content-security-policy",
        "frame-ancestors 'self'; base-uri 'self'; object-src 'none'",
    ),
];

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

/// Adds [`headers_for`] the configured `APP_URL` to the response.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in headers_for(&laravel::config().app.url) {
        headers
            .entry(HeaderName::from_static(name))
            .or_insert(HeaderValue::from_static(value));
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
