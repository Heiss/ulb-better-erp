//! Append-only event log per artifact (#12, WI-04;
//! `okf/architecture/event-log.md`).
//!
//! Bundles call [`append`] when an artifact changes, in the platform or in
//! an external system such as GitLab; nobody appends through REST or MCP,
//! so a user cannot forge history. [`history`] shows an artifact's events
//! to whoever may see the artifact itself, as its resolver decides
//! (`crate::references`). The rules are in `ulb_core::events`; the
//! database refuses every UPDATE, DELETE and TRUNCATE of the table.

mod classes;
mod commands;
mod model;

use std::collections::BTreeSet;

use laravel::db::{self, Json};
use laravel::model::create;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;
use ulb_core::events::{Actor, CheckedEvent, EventError, NewEvent};
use ulb_core::reference::RefId;

pub use model::ArtifactEvent;

use crate::references::{self, BadgeView};

/// Most events of one page of a history.
pub const PAGE: u64 = 50;

/// Why an event is not appended.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppendError {
    /// The event breaks a rule of `ulb_core::events`.
    #[error(transparent)]
    Rule(#[from] EventError),
    /// No artifact type is registered under the ID's prefix.
    #[error("no artifact type `{0}` is registered")]
    UnknownType(String),
    /// A time stamp cannot be stored.
    #[error("the time stamp is out of range")]
    Time,
}

fn timestamp(milliseconds: i64) -> Result<Timestamp, AppendError> {
    Timestamp::from_millisecond(milliseconds).map_err(|_| AppendError::Time)
}

/// Appends `event` with the recording time of Laravel's clock. An event
/// whose source and external ID are stored already is not stored again:
/// the stored one is returned, so a repeated sync is harmless.
///
/// # Errors
///
/// `Ok(Err(..))` when the event breaks a rule or names an unregistered
/// type; a database error.
pub async fn append(event: NewEvent) -> laravel::Result<Result<ArtifactEvent, AppendError>> {
    if references::type_of(event.artifact.prefix()).is_none() {
        return Ok(Err(AppendError::UnknownType(event.artifact.prefix().to_owned())));
    }
    let checked = match event.check(laravel::now().timestamp().as_millisecond()) {
        Ok(checked) => checked,
        Err(error) => return Ok(Err(error.into())),
    };
    let (occurred_at, recorded_at) = match (timestamp(checked.occurred_at_ms), timestamp(checked.recorded_at_ms)) {
        (Ok(occurred_at), Ok(recorded_at)) => (occurred_at, recorded_at),
        _ => return Ok(Err(AppendError::Time)),
    };
    let CheckedEvent {
        artifact,
        actor,
        action,
        source,
        external_id,
        before,
        after,
        fields,
        ..
    } = checked;
    let (actor_id, actor_name) = actor.columns();
    let created = create!(ArtifactEvent {
        artifact_prefix: artifact.prefix().to_owned(),
        artifact_number: artifact.number(),
        actor_id,
        actor_name,
        action,
        source: source.clone(),
        external_id: external_id.clone(),
        occurred_at,
        recorded_at,
        before: before.map(Json),
        after: after.map(Json),
        fields: Json(fields),
    })
    .await;
    match (created, external_id) {
        (Ok(stored), _) => Ok(Ok(stored)),
        (Err(error), Some(external_id)) if db::is_unique_violation(&error) => {
            let stored = ArtifactEvent::query()
                .filter(ArtifactEvent::source.eq(source) & ArtifactEvent::external_id.eq(external_id))
                .first()
                .await?;
            stored.map(Ok).ok_or(error)
        }
        (Err(error), _) => Err(error),
    }
}

/// Who caused an event, as the history shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActorView {
    /// An account of the platform.
    Account {
        /// The account's ID.
        id: u64,
    },
    /// A person known only to the source.
    External {
        /// The name the source tells.
        name: String,
    },
    /// The platform itself.
    System,
    /// An account the viewer may not see as a person (RCH-02, #163): the
    /// event shows that a person acted, not who.
    Hidden,
}

impl From<Actor> for ActorView {
    fn from(actor: Actor) -> Self {
        match actor {
            Actor::Account(id) => Self::Account { id },
            Actor::External(name) => Self::External { name },
            Actor::System => Self::System,
        }
    }
}

/// One event as the history shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EventView {
    /// The event's ID; also the cursor of the next page.
    pub id: u64,
    /// Who.
    pub actor: ActorView,
    /// What, such as `status.changed`.
    pub action: String,
    /// Where, such as `platform` or `gitlab`.
    pub source: String,
    /// When it happened in its source (RFC 3339, UTC).
    pub occurred_at: String,
    /// When the platform recorded it (RFC 3339, UTC).
    pub recorded_at: String,
    /// The state before.
    pub before: Option<Value>,
    /// The state after.
    pub after: Option<Value>,
    /// Top-level fields that changed.
    pub fields: Vec<String>,
}

impl From<ArtifactEvent> for EventView {
    fn from(event: ArtifactEvent) -> Self {
        Self {
            id: event.id,
            actor: Actor::from_columns(event.actor_id, event.actor_name).into(),
            action: event.action,
            source: event.source,
            occurred_at: event.occurred_at.to_string(),
            recorded_at: event.recorded_at.to_string(),
            before: event.before.map(|Json(value)| value),
            after: event.after.map(|Json(value)| value),
            fields: event.fields.0,
        }
    }
}

/// One page of an artifact's history, newest recorded first: an event
/// synced late from GitLab comes before older recordings even if it
/// happened earlier; `occurred_at` tells when it happened.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct History {
    /// The artifact's badge.
    pub badge: BadgeView,
    /// At most [`PAGE`] events, newest first.
    pub events: Vec<EventView>,
    /// Pass as `before` for the next page; `None` on the last page.
    pub next: Option<u64>,
}

/// The events of `id` that `user_id` may see, newest first, before the
/// event `before` when given. An artifact that does not exist and one the
/// viewer may not see give the same `None`.
///
/// # Errors
///
/// A database error.
pub async fn history(user_id: u64, id: &str, before: Option<u64>) -> laravel::Result<Option<History>> {
    let Ok(artifact) = id.parse::<RefId>() else {
        return Ok(None);
    };
    let Some(badge) = references::resolve_one(user_id, &artifact).await? else {
        return Ok(None);
    };
    let mut query = ArtifactEvent::query().filter(
        ArtifactEvent::artifact_prefix.eq(artifact.prefix()) & ArtifactEvent::artifact_number.eq(artifact.number()),
    );
    if let Some(before) = before {
        query = query.filter(ArtifactEvent::id.lt(before));
    }
    let mut rows = query.order_by(ArtifactEvent::id.desc()).limit(PAGE + 1).get().await?;
    let next = if rows.len() as u64 > PAGE {
        rows.truncate(usize::try_from(PAGE).unwrap_or(usize::MAX));
        rows.last().map(|event| event.id)
    } else {
        None
    };
    let mut events: Vec<EventView> = rows.into_iter().map(EventView::from).collect();
    hide_actors(user_id, &mut events).await?;
    Ok(Some(History { badge, events, next }))
}

/// RCH-02 (#163): replaces every account the viewer may not see as a
/// person by [`ActorView::Hidden`] (`crate::org::persons_seen_by`). Seeing
/// an artifact is not seeing who works on it: the division may read a
/// team's artifact without learning who changed it. External names stay
/// until a bundle links them to accounts (#207); person fields in the values
/// follow in #208.
async fn hide_actors(viewer_id: u64, events: &mut [EventView]) -> laravel::Result<()> {
    let accounts: BTreeSet<u64> = events
        .iter()
        .filter_map(|event| match event.actor {
            ActorView::Account { id } => Some(id),
            _ => None,
        })
        .collect();
    if accounts.is_empty() {
        return Ok(());
    }
    let seen = crate::org::persons_seen_by(viewer_id, &accounts).await?;
    for event in events {
        if matches!(event.actor, ActorView::Account { id } if !seen.contains(&id)) {
            event.actor = ActorView::Hidden;
        }
    }
    Ok(())
}
