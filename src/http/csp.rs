//! The Content-Security-Policy of every response (#272, follow-up of the
//! security headers #267).
//!
//! Built assets (production, CI, E2E) get the strict [`policy`]: scripts,
//! styles, images, fonts and connections from the application's own origin
//! only, plus the live server's `ws:`/`wss:` origin when one is set up. While
//! the Vite dev server runs (its `hot` file exists), the page loads its
//! scripts from that server and React Refresh needs an inline preamble, so
//! the policy keeps only the directives that do not touch scripts
//! ([`DEV_POLICY`]). Violations go to [`REPORT_PATH`], an endpoint of our own
//! that logs them.

use std::fmt;

/// Where browsers send violation reports (`report-uri`). No `report-to`:
/// Chromium ignores `report-uri` once `report-to` is present and then sends
/// through the Reporting API in batches, which a headless browser was not
/// seen to deliver at all; `report-uri` arrives at once in Chromium and
/// Firefox (tried 2026-12-10).
pub const REPORT_PATH: &str = "/csp-reports";

/// The directives that hold whatever serves the scripts: no framing by
/// other sites, no `<base>` redirection, no plugins.
pub const DEV_POLICY: &str = "frame-ancestors 'self'; base-uri 'self'; object-src 'none'";

/// The `APP_ENV` in which a running Vite dev server relaxes the policy.
pub const DEV_ENV: &str = "local";

/// Whether the page's scripts come from the Vite dev server: its `hot`
/// file exists and `APP_ENV` is [`DEV_ENV`]. A `hot` file left behind in
/// production or in the tests does not turn the strict policy off.
#[must_use]
pub fn dev_server(app_env: &str, hot_file_exists: bool) -> bool {
    hot_file_exists && app_env == DEV_ENV
}

/// The policy for a response. `dev_server` is whether Vite's dev server
/// serves the scripts; `live` is the live server's origin from
/// [`live_origin`].
#[must_use]
pub fn policy(dev_server: bool, live: Option<&str>) -> String {
    if dev_server {
        return DEV_POLICY.to_owned();
    }
    let connect = live.map_or_else(|| "'self'".to_owned(), |origin| format!("'self' {origin}"));
    format!(
        "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; \
         font-src 'self'; connect-src {connect}; form-action 'self'; {DEV_POLICY}; \
         report-uri {REPORT_PATH}"
    )
}

/// A live server setting that cannot go into the policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveOriginError {
    /// `REVERB_SCHEME` is neither `http` nor `https`.
    Scheme(String),
    /// `REVERB_HOST` holds more than letters, digits, dots and dashes.
    Host(String),
}

impl fmt::Display for LiveOriginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheme(scheme) => write!(f, "REVERB_SCHEME `{scheme}` must be http or https"),
            Self::Host(host) => write!(
                f,
                "REVERB_HOST `{host}` must be a host name or IPv4 address (letters, digits, dots, dashes)"
            ),
        }
    }
}

impl std::error::Error for LiveOriginError {}

/// The origin the browser opens the live server's socket to, from the
/// `REVERB_*` settings the web client is built with. `None` without an app
/// key: then the client opens no socket (`resources/js/shell/live.ts`).
///
/// # Errors
///
/// A scheme or host that would break or widen the policy.
pub fn live_origin(key: &str, scheme: &str, host: &str, port: u16) -> Result<Option<String>, LiveOriginError> {
    if key.trim().is_empty() {
        return Ok(None);
    }
    let socket = match scheme {
        "https" => "wss",
        "http" => "ws",
        other => return Err(LiveOriginError::Scheme(other.to_owned())),
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    if host.is_empty() || !host.chars().all(plain) {
        return Err(LiveOriginError::Host(host.to_owned()));
    }
    Ok(Some(format!("{socket}://{host}:{port}")))
}

/// A violation report as it goes into the log: at most `max` characters,
/// control characters (line breaks included) replaced, so a report cannot
/// forge log lines or fill the log.
#[must_use]
pub fn loggable(report: &str, max: usize) -> String {
    let mut out: String = report
        .chars()
        .take(max)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if report.chars().nth(max).is_some() {
        out.push('…');
    }
    out
}

#[cfg(test)]
#[path = "csp_tests.rs"]
mod tests;
