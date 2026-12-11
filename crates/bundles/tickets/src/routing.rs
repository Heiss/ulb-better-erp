//! Distribution of tickets (#52, TKT-10): the team pulls, the department
//! head pushes to a team, a person assigns themselves; AI suggestions fill
//! a slot (ai-agent). The pure decisions; the commands in the application
//! call these and keep the database consistent.

use serde::Serialize;

/// Most suggestions a ticket shows at once.
pub const MAX_SUGGESTIONS: usize = 5;

/// Most characters of a suggestion's reason; longer ones are cut.
pub const MAX_REASON_CHARS: usize = 200;

/// Why a distribution step is refused; the text is what the caller reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RoutingError {
    /// Someone else already holds the ticket (one owner per ticket).
    #[error("Das Ticket ist bereits einer anderen Person zugewiesen.")]
    Taken,
    /// Only members of the space's team take its tickets.
    #[error("Nur Mitglieder des Teams können Tickets übernehmen.")]
    NotMember,
    /// Only the holder, or who may route, gives a ticket back.
    #[error("Nur wer das Ticket hält oder Tickets verteilen darf, kann es zurückgeben.")]
    NotYours,
    /// A push names the ticket's own space.
    #[error("Das Ticket liegt bereits bei diesem Team.")]
    SameSpace,
    /// The queue has no free ticket to pull.
    #[error("Kein freies Ticket in der Warteschlange.")]
    NothingToPull,
}

impl RoutingError {
    /// The HTTP status of the refusal.
    #[must_use]
    pub const fn status(self) -> u16 {
        match self {
            Self::Taken => 409,
            Self::NotMember | Self::NotYours => 403,
            Self::SameSpace => 422,
            Self::NothingToPull => 404,
        }
    }
}

/// What happens to a ticket's assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    /// The caller becomes the holder.
    Assign,
    /// The holder is removed.
    Release,
    /// Nothing changes (asked again: idempotent).
    Unchanged,
}

/// Self-assignment by `caller` of a ticket held by `holder`; `member` says
/// whether the caller belongs to the team of the ticket's space.
///
/// # Errors
///
/// [`RoutingError::NotMember`] or [`RoutingError::Taken`].
pub fn assign_self(caller: u64, holder: Option<u64>, member: bool) -> Result<Assignment, RoutingError> {
    if !member {
        return Err(RoutingError::NotMember);
    }
    match holder {
        None => Ok(Assignment::Assign),
        Some(holder) if holder == caller => Ok(Assignment::Unchanged),
        Some(_) => Err(RoutingError::Taken),
    }
}

/// Giving back a ticket held by `holder`: its holder may, and who may route
/// tickets of the space (the department head), for any holder.
///
/// # Errors
///
/// [`RoutingError::NotYours`].
pub fn release(caller: u64, holder: Option<u64>, routes: bool) -> Result<Assignment, RoutingError> {
    match holder {
        None => Ok(Assignment::Unchanged),
        Some(holder) if holder == caller || routes => Ok(Assignment::Release),
        Some(_) => Err(RoutingError::NotYours),
    }
}

/// A push moves a ticket from space `from` to another space `to`.
///
/// # Errors
///
/// [`RoutingError::SameSpace`].
pub fn check_route(from: u64, to: u64) -> Result<(), RoutingError> {
    if from == to {
        return Err(RoutingError::SameSpace);
    }
    Ok(())
}

/// A distribution suggestion (the slot for ai-agent): a team's space, a
/// person, or both, with a reason. Only a hint; applying it is a push or
/// an assignment by a person through the commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    /// Who suggests, such as `ai-agent`.
    pub source: String,
    /// The space of the team to push to.
    pub space_id: Option<u64>,
    /// The person to hand the ticket to.
    pub assignee_id: Option<u64>,
    /// Why, as the reader sees it.
    pub reason: String,
}

/// The suggestions a reader is shown: each names a target, every named
/// space is in `spaces` and every person in `persons` (what the reader may
/// see and push to), the reason is not empty; reasons are trimmed and cut
/// to [`MAX_REASON_CHARS`]; at most [`MAX_SUGGESTIONS`], in given order.
#[must_use]
pub fn keep_suggestions(offered: Vec<Suggestion>, spaces: &[u64], persons: &[u64]) -> Vec<Suggestion> {
    offered
        .into_iter()
        .filter(|s| s.space_id.is_some() || s.assignee_id.is_some())
        .filter(|s| s.space_id.is_none_or(|id| spaces.contains(&id)))
        .filter(|s| s.assignee_id.is_none_or(|id| persons.contains(&id)))
        .filter_map(|mut s| {
            let reason: String = s.reason.trim().chars().take(MAX_REASON_CHARS).collect();
            if reason.is_empty() {
                return None;
            }
            s.reason = reason;
            Some(s)
        })
        .take(MAX_SUGGESTIONS)
        .collect()
}

#[cfg(test)]
#[path = "routing_tests.rs"]
mod tests;
