//! Zone V3 reads zone N through N's normal API with a read-only technical
//! account (design point 3 of `okf/architecture/zones.md`, #159), free of
//! the web framework:
//!
//! * [`TOKEN_LENGTH`], [`is_token`], [`token_hash`]: the reader token as N
//!   issues and stores it (only the SHA-256 hash is stored);
//! * [`may_run`]: a read-only account runs `GET` commands only, through REST
//!   and MCP alike;
//! * [`api_url`]: the only addresses zone V3's client sends to, below
//!   `ZONE_N_URL/api/`.

use sha2::{Digest, Sha256};

/// Characters of a reader token: letters and digits (about 285 bits).
pub const TOKEN_LENGTH: usize = 48;

/// Prefix every address of zone V3's client starts with, after `ZONE_N_URL`.
pub const API_PREFIX: &str = "/api/";

/// The only HTTP method a read-only account may use.
pub const READ_METHOD: &str = "GET";

/// Whether `token` has the form N issues: [`TOKEN_LENGTH`] ASCII letters
/// and digits. Anything else is refused before the database is asked.
#[must_use]
pub fn is_token(token: &str) -> bool {
    token.len() == TOKEN_LENGTH && token.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The stored form of a token: SHA-256, lower-case hex. A database leak
/// does not reveal a usable token.
#[must_use]
pub fn token_hash(token: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(token.as_bytes()) {
        hex.push(char::from(HEX[usize::from(byte >> 4)]));
        hex.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    hex
}

/// Whether a read-only account may run a command of HTTP `method`: only
/// `GET` (case as HTTP writes it).
#[must_use]
pub fn may_run(method: &str) -> bool {
    method == READ_METHOD
}

/// Why zone V3's client refuses an address.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiPathError {
    /// The path does not start with `/api/`.
    #[error("`{0}` is not below {API_PREFIX}")]
    NotApi(String),
    /// The path leaves `/api/` or carries a query, a fragment, a backslash,
    /// an empty segment or white space.
    #[error("`{0}` must be a plain path: no `..`, `//`, `?`, `#`, `\\` or white space")]
    NotPlain(String),
}

/// The address of `path` on zone N: `n_url` (as checked by
/// [`super::check_settings`]) without its trailing slashes, then `path`.
/// Queries are added by the client as parameters, never in `path`.
///
/// # Errors
///
/// When `path` is not a plain path below `/api/`.
pub fn api_url(n_url: &str, path: &str) -> Result<String, ApiPathError> {
    if !path.starts_with(API_PREFIX) {
        return Err(ApiPathError::NotApi(path.to_owned()));
    }
    let plain = !path.contains(['?', '#', '\\', '%'])
        && !path.contains(char::is_whitespace)
        && !path.contains("//")
        && !path.split('/').any(|segment| segment == ".." || segment == ".");
    if !plain {
        return Err(ApiPathError::NotPlain(path.to_owned()));
    }
    Ok(format!("{}{path}", n_url.trim_end_matches('/')))
}

/// The `Host` header of zone V3's calls: the authority (host and port) of
/// N's browser address `n_url`, also when V3 connects to another address
/// (`ZONE_N_API_URL`, #213). Zone N trusts only the host of its own
/// `APP_URL` (`400` otherwise, the framework's `TrustHosts`), so V3 names
/// N as N knows itself and N needs no setting of zone V3. `n_url` is a
/// checked address (`https://` or `http://`).
#[must_use]
pub fn host_header(n_url: &str) -> &str {
    let rest = n_url
        .strip_prefix("https://")
        .or_else(|| n_url.strip_prefix("http://"))
        .unwrap_or(n_url);
    &rest[..rest.find('/').unwrap_or(rest.len())]
}

#[cfg(test)]
#[path = "zone_reader_tests.rs"]
mod tests;
