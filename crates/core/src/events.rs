//! Append-only event log per artifact (#12, WI-04;
//! `okf/architecture/event-log.md`).
//!
//! Every change of an artifact becomes one event: who did it, what kind of
//! change, when, and the state before and after. Events are only appended;
//! nothing updates or deletes one (the database refuses it, see the
//! application's `events::log`). Changes that come from an external system,
//! such as GitLab, keep the time stamp of that system next to the time the
//! platform recorded them, so history and metrics (WI-04) can use either.
//!
//! This module holds the pure rules: the keys of actions and sources, the
//! actor, the checks of a new event and the fields a change touches. It
//! needs no clock: the caller passes the recording time from Laravel.

use serde_json::Value;

use crate::reference::RefId;

/// Source of changes made in the platform itself.
pub const PLATFORM: &str = "platform";

/// Source of changes that come from GitLab (`gitlab-sync`).
pub const GITLAB: &str = "gitlab";

/// Most bytes of one side (before or after) as compact JSON, so one event
/// cannot fill the log.
pub const MAX_STATE_BYTES: usize = 64 * 1024;

/// Most characters of an action key.
pub const MAX_ACTION_LEN: usize = 64;

/// Most characters of a source key.
pub const MAX_SOURCE_LEN: usize = 32;

/// Most characters of an external event ID.
pub const MAX_EXTERNAL_ID_LEN: usize = 128;

/// Most characters of an external actor's name.
pub const MAX_ACTOR_NAME_LEN: usize = 255;

/// How far an external time stamp may lie ahead of the recording time, in
/// milliseconds: clocks of other systems drift a little [D].
pub const MAX_SKEW_MS: i64 = 5 * 60 * 1000;

/// Who caused an event.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Actor {
    /// An account of the platform.
    Account(u64),
    /// A person known only to the external source, such as a GitLab user
    /// that has no account here; the name as the source tells it.
    External(String),
    /// The platform itself, such as a scheduled job.
    System,
}

impl Actor {
    /// The two stored columns: account and name. [`Actor::System`] has
    /// neither.
    #[must_use]
    pub fn columns(&self) -> (Option<u64>, Option<String>) {
        match self {
            Self::Account(id) => (Some(*id), None),
            Self::External(name) => (None, Some(name.clone())),
            Self::System => (None, None),
        }
    }

    /// The actor stored as `columns`; an account wins over a name.
    #[must_use]
    pub fn from_columns(account: Option<u64>, name: Option<String>) -> Self {
        match (account, name) {
            (Some(id), _) => Self::Account(id),
            (None, Some(name)) => Self::External(name),
            (None, None) => Self::System,
        }
    }
}

/// Why a new event is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    /// The action is not a key like `status.changed`.
    #[error("`{0}` is not an action key like `status.changed`")]
    Action(String),
    /// The source is not a key like `gitlab`.
    #[error("`{0}` is not a source key like `gitlab`")]
    Source(String),
    /// An external actor needs a printable name of at most
    /// [`MAX_ACTOR_NAME_LEN`] characters.
    #[error("an external actor needs a printable name of at most {MAX_ACTOR_NAME_LEN} characters")]
    ActorName,
    /// External actors exist only for external sources.
    #[error("an external actor needs an external source")]
    ExternalActorOnPlatform,
    /// Before and after are the same: nothing changed.
    #[error("before and after are the same")]
    NoChange,
    /// One side is larger than [`MAX_STATE_BYTES`].
    #[error("before or after is larger than {MAX_STATE_BYTES} bytes")]
    TooLarge,
    /// An external source must tell when the change happened.
    #[error("an event of source `{0}` needs the time stamp of its source")]
    MissingTime(String),
    /// The platform's own events take the recording time.
    #[error("an event of the platform takes the recording time, not one of its own")]
    OwnTimeOnPlatform,
    /// An external event ID needs printable characters, at most
    /// [`MAX_EXTERNAL_ID_LEN`].
    #[error("an external event ID needs printable characters, at most {MAX_EXTERNAL_ID_LEN}")]
    ExternalId,
    /// The platform's own events have no external ID.
    #[error("an event of the platform has no external ID")]
    ExternalIdOnPlatform,
    /// The external time stamp lies more than [`MAX_SKEW_MS`] ahead.
    #[error("the time stamp of the source lies in the future")]
    FromTheFuture,
}

/// An event as a caller hands it in.
#[derive(Debug, Clone, PartialEq)]
pub struct NewEvent {
    /// The artifact that changed.
    pub artifact: RefId,
    /// Who changed it.
    pub actor: Actor,
    /// What kind of change, such as `created` or `status.changed`.
    pub action: String,
    /// Where the change was made: [`PLATFORM`], [`GITLAB`] or another key.
    pub source: String,
    /// When the change happened in the source, in milliseconds since the
    /// epoch; `None` for the platform's own changes.
    pub occurred_at_ms: Option<i64>,
    /// The source's own ID of the change, such as a GitLab event ID: one
    /// change of one source is stored once, so a repeated sync does not
    /// count it twice. `None` for the platform.
    pub external_id: Option<String>,
    /// The state before; `None` when the artifact did not exist.
    pub before: Option<Value>,
    /// The state after; `None` when the artifact is gone.
    pub after: Option<Value>,
}

/// An event that passed [`NewEvent::check`], ready to be stored.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedEvent {
    /// The artifact that changed.
    pub artifact: RefId,
    /// Who changed it.
    pub actor: Actor,
    /// The action key.
    pub action: String,
    /// The source key.
    pub source: String,
    /// When it happened: the source's time, or the recording time.
    pub occurred_at_ms: i64,
    /// When the platform recorded it.
    pub recorded_at_ms: i64,
    /// The source's own ID of the change.
    pub external_id: Option<String>,
    /// The state before.
    pub before: Option<Value>,
    /// The state after.
    pub after: Option<Value>,
    /// Top-level fields whose value differs, sorted ([`changed_fields`]).
    pub fields: Vec<String>,
}

/// Whether `text` is an action key: dot-separated words of lower-case
/// ASCII letters, digits and `_`, each starting with a letter, at most
/// [`MAX_ACTION_LEN`] characters.
#[must_use]
pub fn action_is_valid(text: &str) -> bool {
    text.len() <= MAX_ACTION_LEN
        && text.split('.').all(|word| {
            word.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        })
}

/// Whether `text` is a source key: 2 to [`MAX_SOURCE_LEN`] characters of
/// lower-case ASCII letters, digits and `-`, a letter first.
#[must_use]
pub fn source_is_valid(text: &str) -> bool {
    (2..=MAX_SOURCE_LEN).contains(&text.len())
        && text.as_bytes()[0].is_ascii_lowercase()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Control characters and the invisible format characters that reorder or
/// hide text (bidi controls, zero-width characters, BOM), so a name from
/// another system cannot spoof another in the history.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}'
        )
}

fn text_is_valid(text: &str, max: usize) -> bool {
    let count = text.chars().count();
    (1..=max).contains(&count) && text.trim() == text && !text.chars().any(is_hidden)
}

fn size(state: Option<&Value>) -> usize {
    state.map_or(0, |value| value.to_string().len())
}

/// The top-level fields whose value differs between two objects, sorted.
/// A field present on one side only counts as changed. When a side is no
/// object (or absent), there are no fields to name: the empty list.
#[must_use]
pub fn changed_fields(before: Option<&Value>, after: Option<&Value>) -> Vec<String> {
    let (Some(Value::Object(before)), Some(Value::Object(after))) = (before, after) else {
        return Vec::new();
    };
    let mut fields: Vec<String> = before
        .keys()
        .chain(after.keys())
        .filter(|key| before.get(*key) != after.get(*key))
        .cloned()
        .collect();
    fields.sort();
    fields.dedup();
    fields
}

impl NewEvent {
    /// A change made on the platform itself: no external time stamp and
    /// no external ID. Bundles and tests build their events here, so a new
    /// field of [`NewEvent`] gets its default in one place.
    #[must_use]
    pub fn on_platform(
        artifact: RefId,
        actor: Actor,
        action: impl Into<String>,
        before: Option<Value>,
        after: Option<Value>,
    ) -> Self {
        Self {
            artifact,
            actor,
            action: action.into(),
            source: PLATFORM.to_owned(),
            occurred_at_ms: None,
            external_id: None,
            before,
            after,
        }
    }

    /// The external actor's name and the external ID: clean, and only for
    /// an external source.
    fn check_external(&self, platform: bool) -> Result<(), EventError> {
        if let Actor::External(name) = &self.actor {
            if !text_is_valid(name, MAX_ACTOR_NAME_LEN) {
                return Err(EventError::ActorName);
            }
            if platform {
                return Err(EventError::ExternalActorOnPlatform);
            }
        }
        if let Some(id) = &self.external_id {
            if !text_is_valid(id, MAX_EXTERNAL_ID_LEN) {
                return Err(EventError::ExternalId);
            }
            if platform {
                return Err(EventError::ExternalIdOnPlatform);
            }
        }
        Ok(())
    }

    /// Checks the event against the rules and stamps it with the recording
    /// time `recorded_at_ms` (milliseconds since the epoch, from Laravel).
    ///
    /// # Errors
    ///
    /// An [`EventError`] for the first rule the event breaks.
    pub fn check(self, recorded_at_ms: i64) -> Result<CheckedEvent, EventError> {
        if !action_is_valid(&self.action) {
            return Err(EventError::Action(self.action));
        }
        if !source_is_valid(&self.source) {
            return Err(EventError::Source(self.source));
        }
        let platform = self.source == PLATFORM;
        self.check_external(platform)?;
        if self.before.is_some() && self.before == self.after {
            return Err(EventError::NoChange);
        }
        if size(self.before.as_ref()).max(size(self.after.as_ref())) > MAX_STATE_BYTES {
            return Err(EventError::TooLarge);
        }
        let occurred_at_ms = match (platform, self.occurred_at_ms) {
            (true, None) => recorded_at_ms,
            (true, Some(_)) => return Err(EventError::OwnTimeOnPlatform),
            (false, None) => return Err(EventError::MissingTime(self.source)),
            (false, Some(at)) if at > recorded_at_ms.saturating_add(MAX_SKEW_MS) => {
                return Err(EventError::FromTheFuture);
            }
            (false, Some(at)) => at,
        };
        let fields = changed_fields(self.before.as_ref(), self.after.as_ref());
        Ok(CheckedEvent {
            artifact: self.artifact,
            actor: self.actor,
            action: self.action,
            source: self.source,
            occurred_at_ms,
            recorded_at_ms,
            external_id: self.external_id,
            before: self.before,
            after: self.after,
            fields,
        })
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
