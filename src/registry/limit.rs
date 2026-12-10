//! One limit per account on write commands, the same for REST and MCP
//! (#237, core risk C11): every command other than `GET` counts against
//! `WRITE_LIMIT_PER_MINUTE` (default [`DEFAULT_PER_MINUTE`]) in
//! `registry::execute`, before its hook or `run`, so a refused call has no
//! side effect.

use laravel::config::Section;
use laravel::rate_limit::{self, Limit};

/// Write commands per account and minute when the setting is not set. The
/// load test of #184 writes about 20 a minute per user at its shortest
/// think time; a person in the browser writes far fewer.
pub const DEFAULT_PER_MINUTE: u32 = 60;

/// The highest accepted value; above it the limit protects nothing.
pub const MAX_PER_MINUTE: u32 = 10_000;

/// The setting as read from the environment; checked by [`WriteLimit::check`].
#[derive(Debug, Clone, Section)]
pub struct WriteLimit {
    /// Write commands per account and minute, 1 to [`MAX_PER_MINUTE`].
    #[env("WRITE_LIMIT_PER_MINUTE")]
    pub per_minute: Option<String>,
}

impl WriteLimit {
    /// The checked number of write commands per minute: the default when
    /// not set or blank.
    ///
    /// # Errors
    ///
    /// When the value is no whole number from 1 to [`MAX_PER_MINUTE`]; the
    /// start stops (`src/app.rs`).
    pub fn check(&self) -> Result<u32, String> {
        match self
            .per_minute
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            None => Ok(DEFAULT_PER_MINUTE),
            Some(text) => text
                .parse::<u32>()
                .ok()
                .filter(|value| (1..=MAX_PER_MINUTE).contains(value))
                .ok_or_else(|| {
                    format!("`WRITE_LIMIT_PER_MINUTE` must be a whole number from 1 to {MAX_PER_MINUTE}, not `{text}`")
                }),
        }
    }
}

/// The rate limiter's key of `user_id`'s write commands.
#[must_use]
pub fn key(user_id: u64) -> String {
    format!("registry:write:{user_id}")
}

/// Counts one write command of `user_id`; `429` with `Retry-After` when the
/// account is over the limit. The start already stopped on an invalid
/// setting; here it falls back to the default.
///
/// # Errors
///
/// `429`, or a cache error.
pub async fn count(user_id: u64) -> laravel::Result<()> {
    let per_minute = laravel::config()
        .section::<WriteLimit>()
        .check()
        .unwrap_or(DEFAULT_PER_MINUTE);
    rate_limit::attempt(&key(user_id), Limit::per_minute(per_minute)).await??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_PER_MINUTE, MAX_PER_MINUTE, WriteLimit, key};

    fn check(value: Option<&str>) -> Result<u32, String> {
        WriteLimit {
            per_minute: value.map(str::to_owned),
        }
        .check()
    }

    #[test]
    fn the_limit_is_a_whole_number_with_a_default() {
        assert_eq!(check(None), Ok(DEFAULT_PER_MINUTE));
        assert_eq!(check(Some("  ")), Ok(DEFAULT_PER_MINUTE));
        assert_eq!(check(Some(" 3 ")), Ok(3));
        assert_eq!(check(Some("1")), Ok(1));
        assert_eq!(check(Some(&MAX_PER_MINUTE.to_string())), Ok(MAX_PER_MINUTE));
        for bad in ["0", "-1", "1.5", "many", &(MAX_PER_MINUTE + 1).to_string()] {
            assert!(
                check(Some(bad)).is_err_and(|problem| problem.contains("WRITE_LIMIT_PER_MINUTE")),
                "{bad}"
            );
        }
    }

    #[test]
    fn each_account_has_its_own_counter() {
        assert_eq!(key(7), "registry:write:7");
        assert_ne!(key(7), key(8));
    }
}
