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

/// Action of a move of an artifact from one scope into another (#148):
/// `before` and `after` are `{"scope": <key>}`, and the event belongs to
/// the scope the artifact leaves.
pub const SCOPE_CHANGED: &str = "scope.changed";

/// First key of the database lock per artifact (`pg_advisory_xact_lock`
/// with two keys, a key space apart from the one-key locks of other
/// tables): the issue that brought it, #148.
pub const LOCK_CLASS: i32 = 148;

/// Second key of the lock per artifact: FNV-1a of the artifact's ID,
/// folded into 32 bits. Two IDs may share a key; they then wait for each
/// other, which is safe.
#[must_use]
pub fn lock_key(artifact: &RefId) -> i32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in artifact.to_string().bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    i32::from_ne_bytes(hash.to_ne_bytes())
}

/// Most characters of a scope key.
pub const MAX_SCOPE_LEN: usize = 64;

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
    /// The scope is not a key like `space:12`.
    #[error("`{0}` is not a scope key like `space:12`")]
    Scope(String),
    /// A move needs the scope it leaves as the event's scope, and before
    /// and after as `{"scope": <key>}` with two different keys.
    #[error("a move needs before and after as two different scopes, and the event in the scope it leaves")]
    ScopeChange,
    /// The artifact is in another scope than the event names, and no move
    /// was recorded: every move is an event of its own.
    #[error("the artifact is in scope `{current}`, not `{named}`: record the move first")]
    MovedWithoutEvent {
        /// The scope the artifact is in after its last event.
        current: String,
        /// The scope the new event names; empty for none.
        named: String,
    },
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
    /// The scope the artifact was in when the event happened, such as
    /// `space:12`, as the artifact's type names it; for a move, the scope
    /// it leaves. Only whoever may see this scope sees the values (#148).
    /// `None` for a type without scopes.
    pub scope: Option<String>,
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
    /// The scope at the time of the event ([`NewEvent::scope`]).
    pub scope: Option<String>,
}

impl CheckedEvent {
    /// The scope the artifact is in after this event: the new scope of a
    /// move, else the event's own.
    #[must_use]
    pub fn scope_after(&self) -> Option<&str> {
        scope_after(&self.action, self.scope.as_deref(), self.after.as_ref())
    }
}

/// The scope an artifact is in after an event with `action`, own `scope`
/// and state `after`: the new scope of a move, else the event's own. The
/// stored events answer it the same way as [`CheckedEvent::scope_after`].
#[must_use]
pub fn scope_after<'a>(action: &str, scope: Option<&'a str>, after: Option<&'a Value>) -> Option<&'a str> {
    if action == SCOPE_CHANGED {
        return scope_of(after);
    }
    scope
}

/// Whether `text` is a scope key: 1 to [`MAX_SCOPE_LEN`] characters of
/// lower-case ASCII letters, digits and `:`, `-`, `_`, `.`, `/`, a letter
/// first, such as `space:12` or `unit:4/v2`.
#[must_use]
pub fn scope_is_valid(text: &str) -> bool {
    text.len() <= MAX_SCOPE_LEN
        && text.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b":-_./".contains(&byte))
}

/// The `scope` of a side `{"scope": <key>}`.
fn scope_of(side: Option<&Value>) -> Option<&str> {
    side?.get("scope")?.as_str()
}

/// Whether the artifact may carry the new event: when the artifact is in a
/// scope (`current`, after its last event), the event must name that
/// scope; a move names it as the scope it leaves. So a move nobody
/// recorded cannot slip by. An artifact without events or scope takes any
/// event.
///
/// # Errors
///
/// [`EventError::MovedWithoutEvent`] when the scopes differ.
pub fn check_continuity(current: Option<&str>, event: &CheckedEvent) -> Result<(), EventError> {
    match current {
        Some(current) if event.scope.as_deref() != Some(current) => Err(EventError::MovedWithoutEvent {
            current: current.to_owned(),
            named: event.scope.clone().unwrap_or_default(),
        }),
        _ => Ok(()),
    }
}

/// Whether a viewer of the artifact sees an event's `before` and `after`
/// (#148): only if the viewer may see the scope the artifact had when the
/// event happened (`visible`, as the type's scope resolver answers today).
/// A type without scopes shows the values of its unscoped events to every
/// viewer of the artifact; everything else that does not fit is hidden
/// (fail closed).
#[must_use]
pub fn values_visible(scoped_type: bool, scope: Option<&str>, visible: &[String]) -> bool {
    match (scoped_type, scope) {
        (false, None) => true,
        (true, Some(scope)) => visible.iter().any(|key| key == scope),
        _ => false,
    }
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

/// Checks a link of the external person `name` of `source` to an account
/// (RCH-02, #207): the source is an external source key and the name is
/// one an event may carry.
///
/// # Errors
///
/// [`EventError::Source`] for a bad key, [`EventError::ExternalActorOnPlatform`]
/// for the platform, [`EventError::ActorName`] for a bad name.
pub fn check_link(source: &str, name: &str) -> Result<(), EventError> {
    if !source_is_valid(source) {
        return Err(EventError::Source(source.to_owned()));
    }
    if source == PLATFORM {
        return Err(EventError::ExternalActorOnPlatform);
    }
    if !text_is_valid(name, MAX_ACTOR_NAME_LEN) {
        return Err(EventError::ActorName);
    }
    Ok(())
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
    /// A move of `artifact` by `actor` in the platform from scope `from`
    /// into scope `to` ([`SCOPE_CHANGED`]).
    #[must_use]
    pub fn scope_changed(artifact: RefId, actor: Actor, from: &str, to: &str) -> Self {
        Self {
            artifact,
            actor,
            action: SCOPE_CHANGED.to_owned(),
            source: PLATFORM.to_owned(),
            occurred_at_ms: None,
            external_id: None,
            before: Some(serde_json::json!({ "scope": from })),
            after: Some(serde_json::json!({ "scope": to })),
            scope: Some(from.to_owned()),
        }
    }

    /// The scope key, and a move's sides.
    fn check_scope(&self) -> Result<(), EventError> {
        if let Some(scope) = &self.scope
            && !scope_is_valid(scope)
        {
            return Err(EventError::Scope(scope.clone()));
        }
        if self.action != SCOPE_CHANGED {
            return Ok(());
        }
        let from = scope_of(self.before.as_ref());
        let to = scope_of(self.after.as_ref());
        match (from, to) {
            (Some(from), Some(to)) if self.scope.as_deref() == Some(from) && from != to && scope_is_valid(to) => Ok(()),
            _ => Err(EventError::ScopeChange),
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
        self.check_scope()?;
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
            scope: self.scope,
        })
    }
}

/// The marker that replaces a redacted value.
pub const REDACTED: &str = "[gelöscht]";

/// The action of the event a redaction appends.
pub const REDACTED_ACTION: &str = "redacted";

/// Most characters of a field name in a redaction.
pub const MAX_FIELD_LEN: usize = 128;

/// Most fields one redaction names.
pub const MAX_REDACT_FIELDS: usize = 64;

/// Fewest and most characters of a redaction's reason.
pub const REASON_LEN: std::ops::RangeInclusive<usize> = 10..=500;

/// Why a redaction is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RedactError {
    /// Neither a field nor the actor's name is to be redacted.
    #[error("name at least one field or blank the actor's name")]
    Nothing,
    /// A field name is empty, too long or holds hidden characters.
    #[error("`{0}` is no field name")]
    Field(String),
    /// More than [`MAX_REDACT_FIELDS`] fields.
    #[error("at most {MAX_REDACT_FIELDS} fields per redaction")]
    TooManyFields,
    /// The reason is too short, too long or holds hidden characters.
    #[error("the reason needs 10 to 500 printable characters")]
    Reason,
    /// Only an account or the system redacts, never an external name.
    #[error("only an account or the system can redact")]
    ExternalActor,
}

/// A request to redact personal data in one stored event (GDPR art. 17;
/// `okf/architecture/event-log.md`). Values of the named top-level fields
/// of `before` and `after` become [`REDACTED`]; everything else stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    /// The event to redact.
    pub event_id: u64,
    /// Top-level fields whose values go.
    pub fields: Vec<String>,
    /// Whether the external actor's name goes too.
    pub blank_actor_name: bool,
    /// Why, as the redaction event keeps it; no personal data.
    pub reason: String,
    /// Who redacts.
    pub actor: Actor,
}

impl Redaction {
    /// Checks the request; the fields come back sorted, without repeats.
    ///
    /// # Errors
    ///
    /// A [`RedactError`] for the first rule the request breaks.
    pub fn check(mut self) -> Result<Self, RedactError> {
        if let Actor::External(_) = self.actor {
            return Err(RedactError::ExternalActor);
        }
        let reason_len = self.reason.chars().count();
        if !REASON_LEN.contains(&reason_len) || self.reason.trim() != self.reason || self.reason.chars().any(is_hidden)
        {
            return Err(RedactError::Reason);
        }
        self.fields.sort();
        self.fields.dedup();
        if self.fields.len() > MAX_REDACT_FIELDS {
            return Err(RedactError::TooManyFields);
        }
        if let Some(bad) = self.fields.iter().find(|field| !text_is_valid(field, MAX_FIELD_LEN)) {
            return Err(RedactError::Field(bad.clone()));
        }
        if self.fields.is_empty() && !self.blank_actor_name {
            return Err(RedactError::Nothing);
        }
        Ok(self)
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "events_redaction_tests.rs"]
mod redaction_tests;
