//! The endpoint browsers send Content-Security-Policy violations to (#272).
//! It is global middleware, not a route: after the zone's network check,
//! before sessions, the request token and the second factor, none of which
//! a browser's report carries; and the route files stay untouched
//! (`okf/architecture/patterns/central-lists.md`).
//! It only logs: a violation in production is a bug of ours or an attack,
//! and either way the operator should see it. Anyone can post here (a
//! browser sends no session token with a report), so the body is capped,
//! the log line is shortened and stripped of line breaks, and each address
//! gets a capped number of reports per minute.

use crate::http::csp;
use laravel::axum::body::to_bytes;
use laravel::http::{IntoResponse, Method, Next, Request, Response, StatusCode, middleware};
use laravel::rate_limit::{self, Limit};

/// The largest report body read; a browser's report is a few hundred bytes.
pub const MAX_BODY: usize = 16 * 1024;

/// Reports logged per address and minute; the rest get `429`. Many people
/// can share one address behind the library's NAT, and one page can break
/// several rules at once, so the cap is set for a building, not a person.
pub const PER_MINUTE: u32 = 120;

/// Characters of a report that go into the log.
pub const LOGGED_CHARS: usize = 2000;

/// Logs one report (`report-uri`'s `application/csp-report`, any body
/// read as text) and answers `204`.
///
/// # Errors
///
/// `429` over the limit, `413` for a body over [`MAX_BODY`].
pub async fn store(request: Request) -> laravel::Result<StatusCode> {
    let key = format!("csp-reports:{}", request.ip());
    rate_limit::attempt(&key, Limit::per_minute(PER_MINUTE)).await??;
    let Ok(body) = to_bytes(request.into_http().into_body(), MAX_BODY).await else {
        return Ok(StatusCode::PAYLOAD_TOO_LARGE);
    };
    let report = csp::loggable(&String::from_utf8_lossy(&body), LOGGED_CHARS);
    tracing::warn!(target: "csp", %report, "content security policy violation");
    Ok(StatusCode::NO_CONTENT)
}

/// Answers `POST` [`csp::REPORT_PATH`] with [`store`]; every other request
/// goes on.
#[middleware]
pub async fn csp_reports(request: Request, next: Next) -> laravel::Result<Response> {
    if request.method() == Method::POST && request.path() == csp::REPORT_PATH {
        return Ok(store(request).await?.into_response());
    }
    Ok(next.run(request).await)
}
