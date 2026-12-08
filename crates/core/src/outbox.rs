//! Outbox for notifications and side effects as jobs (TKT-06, KAD-08,
//! `okf/architecture/outbox.md`).
//!
//! A part that causes a side effect (a mail, a GitLab write, a webhook)
//! does not perform it. It writes an outbox entry in the same database
//! transaction as its own change; a job delivers the entry later. So the
//! effect happens if and only if the change commits, and a failing receiver
//! never rolls back the change.
//!
//! This module is pure: it validates the entry's names, computes the retry
//! schedule and decides the next state after each attempt. The application
//! (`src/outbox/`) stores the rows, claims due entries and runs the
//! handlers. Times are Unix seconds that the caller takes from Laravel's
//! clock.
//!
//! Idempotency has two halves: the outbox stores one entry per
//! [`DedupeKey`] (a second write with the same key is a no-op), and the
//! handler hands the key to the receiver (mail `Message-ID`, webhook
//! `Idempotency-Key` header, a GitLab marker), so a delivery that is
//! repeated after a crash is recognised by the receiver.

use std::fmt;

/// Longest kind name, in bytes.
pub const KIND_MAX: usize = 64;
/// Longest dedupe key, in bytes (fits a unique `VARCHAR(191)` index).
pub const KEY_MAX: usize = 191;
/// Longest stored error text, in characters.
pub const ERROR_MAX: usize = 2000;
/// Seconds a claimed entry stays reserved for one attempt. A worker that
/// dies mid-delivery leaves the entry `running`; after the lease it is due
/// again, so the attempt is retried instead of lost.
pub const LEASE_SECONDS: i64 = 300;

/// Why a name or a step is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutboxError {
    /// The kind does not match `[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+`.
    #[error("invalid kind `{0}`: use dotted lower-case names such as `mail.send`, at most 64 bytes")]
    Kind(String),
    /// The dedupe key is empty, too long or contains control characters.
    #[error("invalid dedupe key: 1 to 191 bytes without control characters")]
    Key,
    /// A status string that the table cannot hold.
    #[error("unknown outbox status `{0}`")]
    Status(String),
    /// The operator asked to retry an entry that has not failed.
    #[error("only a failed entry can be retried; this one is {0}")]
    NotFailed(Status),
}

/// The type of a side effect, such as `mail.send` or `gitlab.issue.update`.
/// One handler per kind delivers it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Kind(String);

impl Kind {
    /// A kind from its name.
    ///
    /// # Errors
    ///
    /// [`OutboxError::Kind`] unless the name has at least two dot-separated
    /// parts, each starting with a lower-case letter and holding only
    /// lower-case letters, digits and `-`, and is at most [`KIND_MAX`] bytes.
    pub fn new(name: &str) -> Result<Self, OutboxError> {
        let part_ok = |part: &str| {
            part.starts_with(|c: char| c.is_ascii_lowercase())
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        let parts: Vec<&str> = name.split('.').collect();
        if name.len() > KIND_MAX || parts.len() < 2 || !parts.into_iter().all(part_ok) {
            return Err(OutboxError::Kind(name.to_owned()));
        }
        Ok(Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The identity of one side effect, chosen by the caller so that the same
/// effect always gets the same key (for example `ticket-42-created-mail-7`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DedupeKey(String);

impl DedupeKey {
    /// A key from its text.
    ///
    /// # Errors
    ///
    /// [`OutboxError::Key`] for an empty key, one longer than [`KEY_MAX`]
    /// bytes or one with a control character.
    pub fn new(text: &str) -> Result<Self, OutboxError> {
        if text.is_empty() || text.len() > KEY_MAX || text.chars().any(char::is_control) {
            return Err(OutboxError::Key);
        }
        Ok(Self(text.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// State of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Waiting until `available_at`.
    Pending,
    /// Claimed by a worker until `available_at` (the lease).
    Running,
    /// Delivered; never runs again.
    Done,
    /// Given up; visible to the operator, runs again only after a retry.
    Failed,
}

impl Status {
    /// Every status, in the order of the lifecycle.
    pub const ALL: [Self; 4] = [Self::Pending, Self::Running, Self::Done, Self::Failed];

    /// The stored name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    /// The status of a stored name.
    ///
    /// # Errors
    ///
    /// [`OutboxError::Status`] for any other text.
    pub fn parse(text: &str) -> Result<Self, OutboxError> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == text)
            .ok_or_else(|| OutboxError::Status(text.to_owned()))
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Whether a worker may claim an entry now: a pending entry whose time has
/// come, or a running entry whose lease ran out (its worker died).
#[must_use]
pub fn is_due(status: Status, available_at: i64, now: i64) -> bool {
    matches!(status, Status::Pending | Status::Running) && available_at <= now
}

/// How often and how late a failing entry is tried again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Attempts in total, the first one included; at least 1.
    pub max_attempts: u32,
    /// Wait before the second attempt, in seconds.
    pub first_delay: i64,
    /// Longest wait between two attempts, in seconds.
    pub max_delay: i64,
}

impl RetryPolicy {
    /// [D] 8 attempts, waits 30 s, 1, 2, 4, 8, 16, 32 min: a receiver that
    /// is down for about an hour still gets the effect, and the operator
    /// sees the failure after about 63 minutes.
    pub const DEFAULT: Self = Self {
        max_attempts: 8,
        first_delay: 30,
        max_delay: 3600,
    };

    /// Seconds to wait after the `failed`-th failed attempt (1 for the
    /// first): `first_delay * 2^(failed - 1)`, capped at `max_delay`.
    #[must_use]
    pub fn delay_after(&self, failed: u32) -> i64 {
        let doublings = failed.saturating_sub(1).min(32);
        self.first_delay.saturating_mul(1_i64 << doublings).min(self.max_delay)
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a handler reports about one attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The receiver has the effect (also when it had it already).
    Delivered,
    /// A temporary failure (timeout, 5xx, receiver down): try again later.
    Retry(String),
    /// A failure that a retry cannot fix (4xx, invalid payload, no
    /// handler): stop and show it to the operator.
    Reject(String),
}

/// The state an entry moves to after an attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Status [`Status::Done`].
    Done,
    /// Status [`Status::Pending`] again, due at `at`, keeping the error.
    RetryAt {
        /// Unix seconds of the next attempt.
        at: i64,
        /// The error of this attempt, shortened to [`ERROR_MAX`].
        error: String,
    },
    /// Status [`Status::Failed`], with the error for the operator.
    Failed {
        /// The error of this attempt, shortened to [`ERROR_MAX`].
        error: String,
    },
}

impl Next {
    /// The status this step stores.
    #[must_use]
    pub const fn status(&self) -> Status {
        match self {
            Self::Done => Status::Done,
            Self::RetryAt { .. } => Status::Pending,
            Self::Failed { .. } => Status::Failed,
        }
    }
}

/// The next state after attempt number `attempt` (1 for the first) ended
/// with `outcome` at `now`. A temporary failure is retried until
/// `policy.max_attempts` attempts were made; then the entry fails.
#[must_use]
pub fn after_attempt(policy: &RetryPolicy, attempt: u32, outcome: Outcome, now: i64) -> Next {
    match outcome {
        Outcome::Delivered => Next::Done,
        Outcome::Reject(error) => Next::Failed { error: shorten(&error) },
        Outcome::Retry(error) if attempt >= policy.max_attempts => Next::Failed { error: shorten(&error) },
        Outcome::Retry(error) => Next::RetryAt {
            at: now.saturating_add(policy.delay_after(attempt)),
            error: shorten(&error),
        },
    }
}

/// Checks an operator's retry of an entry in `status`: allowed only for a
/// failed entry. The application then stores it as pending, due now, with
/// its attempts reset to 0, so it gets the full schedule again.
///
/// # Errors
///
/// [`OutboxError::NotFailed`] for any other status.
pub fn check_retry(status: Status) -> Result<(), OutboxError> {
    if status == Status::Failed {
        Ok(())
    } else {
        Err(OutboxError::NotFailed(status))
    }
}

/// `error` cut to at most [`ERROR_MAX`] characters, so a receiver that
/// answers with a whole HTML page cannot fill the table.
#[must_use]
pub fn shorten(error: &str) -> String {
    error.chars().take(ERROR_MAX).collect()
}

#[cfg(test)]
#[path = "outbox_tests.rs"]
mod tests;
