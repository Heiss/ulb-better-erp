//! How the service team handles a ticket (#50, TKT-05): the status it sets
//! by hand, the deadline from the SLA or set by hand, and internal notes
//! that never reach the requester. No framework, no database; times are
//! seconds since the Unix epoch (UTC).

use serde::Serialize;

/// Status of a ticket, set by hand by the service team [V].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Not looked at yet; every ticket starts here.
    New,
    /// The team works on it.
    Open,
    /// The team waits for the requester or someone else.
    Waiting,
    /// Answered; the requester may still write.
    Resolved,
    /// Done.
    Closed,
}

impl Status {
    /// Every status, in the order the team moves through them.
    pub const ALL: [Self; 5] = [Self::New, Self::Open, Self::Waiting, Self::Resolved, Self::Closed];

    /// The stored value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Open => "open",
            Self::Waiting => "waiting",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
        }
    }

    /// The status of a stored or asked value; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.as_str() == value)
    }

    /// Whether the team is done with it: a deadline no longer runs.
    #[must_use]
    pub const fn is_done(self) -> bool {
        matches!(self, Self::Resolved | Self::Closed)
    }
}

/// The stored values, for the commands' input schema.
#[must_use]
pub fn status_values() -> Vec<&'static str> {
    Status::ALL.iter().map(|status| status.as_str()).collect()
}

/// Where a ticket's deadline comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeadlineSource {
    /// Computed by the SLA (bundle sla-workflows).
    Sla,
    /// Set by hand by the service team.
    Manual,
}

/// A ticket's deadline as the team sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    /// Due at, seconds since the epoch.
    pub at: i64,
    /// Where it comes from.
    pub source: DeadlineSource,
}

/// The deadline in force: one set by hand wins over the SLA's [V]; taking
/// the hand-set one away brings the SLA's back.
#[must_use]
pub fn deadline(manual: Option<i64>, sla: Option<i64>) -> Option<Deadline> {
    manual
        .map(|at| Deadline {
            at,
            source: DeadlineSource::Manual,
        })
        .or_else(|| {
            sla.map(|at| Deadline {
                at,
                source: DeadlineSource::Sla,
            })
        })
}

/// Whether `deadline` has passed at `now` while the team is not done.
#[must_use]
pub fn is_overdue(deadline: Option<Deadline>, status: Status, now: i64) -> bool {
    !status.is_done() && deadline.is_some_and(|deadline| deadline.at < now)
}

/// Why a deadline is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeadlineError {
    /// Before the ticket came in.
    #[error("Die Frist liegt vor dem Eingang des Tickets.")]
    BeforeCreation,
    /// More than [`MAX_DEADLINE_DAYS`] days after the ticket came in.
    #[error("Die Frist liegt mehr als {MAX_DEADLINE_DAYS} Tage nach dem Eingang des Tickets.")]
    TooFar,
}

/// Furthest a deadline may lie after the ticket came in.
pub const MAX_DEADLINE_DAYS: i64 = 366;

/// A deadline `at` for a ticket that came in at `created`: not before it,
/// at most [`MAX_DEADLINE_DAYS`] days after it.
///
/// # Errors
///
/// [`DeadlineError::BeforeCreation`] or [`DeadlineError::TooFar`].
pub fn check_deadline(at: i64, created: i64) -> Result<i64, DeadlineError> {
    if at < created {
        return Err(DeadlineError::BeforeCreation);
    }
    if at - created > MAX_DEADLINE_DAYS * 86_400 {
        return Err(DeadlineError::TooFar);
    }
    Ok(at)
}

/// Whether a reader in `team` role reads an entry that is `internal`: an
/// internal note is the team's only, never the requester's, on any door
/// (page, REST, MCP, mail).
#[must_use]
pub const fn reads_entry(team: bool, internal: bool) -> bool {
    team || !internal
}

#[cfg(test)]
#[path = "handling_tests.rs"]
mod tests;
