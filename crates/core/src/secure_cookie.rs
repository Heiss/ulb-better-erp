//! Production start refused when the session cookie would not be `Secure`
//! (#204, security audit 2026-12-09).
//!
//! Laravel gives the session and XSRF cookies the `Secure` flag from
//! `SESSION_SECURE_COOKIE`, or, when that is unset, only when `APP_URL`
//! starts with `https://`. An operator who publishes the app under a real
//! host name with an `http://` `APP_URL` would get cookies that the browser
//! also sends over plain HTTP. [`check`] refuses that start in
//! `production`; a loopback `APP_URL` stays allowed so that
//! `docker compose up` with its defaults still starts.

/// The `APP_ENV` in which an unsecured cookie stops the start.
pub const PRODUCTION: &str = "production";

/// Host names and addresses that count as the operator's own machine.
pub const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

/// Checks the cookie setting against the environment and `APP_URL`.
/// `secure` is what Laravel will give the cookies
/// (`laravel::cookie::secure`).
///
/// # Errors
///
/// Returns the message to stop the start with.
pub fn check(app_env: &str, secure: bool, app_url: &str) -> Result<(), String> {
    if secure || app_env != PRODUCTION || is_loopback(app_url) {
        return Ok(());
    }
    Err(format!(
        "APP_ENV=production with APP_URL `{app_url}` would send the session cookie over plain HTTP: \
         set APP_URL to an https:// address or SESSION_SECURE_COOKIE=true"
    ))
}

/// Whether the host of `url` is a loopback name or address. An address
/// that cannot be read is not loopback, so the check fails closed.
#[must_use]
pub fn is_loopback(url: &str) -> bool {
    host(url).is_some_and(|host| {
        LOOPBACK_HOSTS
            .iter()
            .any(|loopback| host.eq_ignore_ascii_case(loopback))
    })
}

/// The host of `scheme://[user@]host[:port][/path]`, without the brackets
/// of an IPv6 address.
fn host(url: &str) -> Option<&str> {
    let (_, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split_once(']')?.0
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    (!host.is_empty()).then_some(host)
}

#[cfg(test)]
#[path = "secure_cookie_tests.rs"]
mod tests;
