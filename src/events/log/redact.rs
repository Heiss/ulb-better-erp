//! GDPR redaction of personal data in stored events (#149, art. 17;
//! `okf/architecture/event-log.md`). The database function
//! `artifact_events_redact` does the work as the table's owner; this side
//! checks the request, switches to the role `ulb_maintenance` for the one
//! call and maps the answers. The runtime role cannot execute the function.

use laravel::db::{self, Json};
use ulb_core::events::{self as rules, Actor, RedactError, Redaction};
use ulb_core::reference::RefId;

use super::ArtifactEvent;

/// The role that may execute the redaction function.
pub const MAINTENANCE_ROLE: &str = "ulb_maintenance";

/// Why a redaction does not happen.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RedactionRefused {
    /// The request breaks a rule of `ulb_core::events`.
    #[error(transparent)]
    Rule(#[from] RedactError),
    /// No event has this ID.
    #[error("no event {0}")]
    NotFound(u64),
    /// None of the named fields is in the event, and the actor's name stays.
    #[error("none of the fields is in event {0}")]
    NothingThere(u64),
}

fn has_any(state: Option<&Json<serde_json::Value>>, fields: &[String]) -> bool {
    state
        .and_then(|Json(value)| value.as_object())
        .is_some_and(|object| fields.iter().any(|field| object.contains_key(field)))
}

/// Redacts one event and returns the ID of the `redacted` event it appends.
///
/// # Errors
///
/// `Ok(Err(..))` for a refused request; a database error, such as
/// "permission denied" when the connection may not take the role
/// [`MAINTENANCE_ROLE`].
pub async fn redact(request: Redaction) -> laravel::Result<Result<u64, RedactionRefused>> {
    let request = match request.check() {
        Ok(request) => request,
        Err(error) => return Ok(Err(error.into())),
    };
    let Some(event) = ArtifactEvent::find(request.event_id).await? else {
        return Ok(Err(RedactionRefused::NotFound(request.event_id)));
    };
    let blanks_name = request.blank_actor_name && event.actor_name.is_some();
    if !blanks_name
        && !has_any(event.before.as_ref(), &request.fields)
        && !has_any(event.after.as_ref(), &request.fields)
    {
        return Ok(Err(RedactionRefused::NothingThere(request.event_id)));
    }
    let actor_id = match request.actor {
        Actor::Account(id) => Some(id),
        Actor::System | Actor::External(_) => None,
    };
    let event_id = request.event_id;
    let fields = Json(request.fields);
    let blank = request.blank_actor_name;
    let reason = request.reason;
    let now = laravel::now().timestamp();
    // The `redacted` event continues the artifact's scope (#148), so it
    // takes the artifact's lock like every append.
    let artifact: RefId = format!("{}-{}", event.artifact_prefix, event.artifact_number)
        .parse()
        .map_err(|_| laravel::abort_with(500, "stored event names an invalid artifact"))?;
    let class = rules::LOCK_CLASS;
    let key = rules::lock_key(&artifact);
    let id = db::transaction(async move |tx| {
        db::query!(tx, "SELECT pg_advisory_xact_lock({class}, {key})").statement().await?;
        // The caller's role comes back afterwards: `RESET ROLE` would return
        // to the login role, which may have more rights than the caller had.
        let previous = db::query!(tx, "SELECT current_setting('role')").scalar::<String>().await?.unwrap_or_else(|| "none".to_owned());
        tx.query("SET LOCAL ROLE ulb_maintenance").statement().await?;
        let id = db::query!(
            tx,
            "SELECT artifact_events_redact({event_id}, {fields}, {blank}, {reason}, {actor_id}, ({now} AT TIME ZONE 'UTC'))"
        )
        .scalar::<i64>()
        .await?;
        db::query!(tx, "SELECT set_config('role', {previous}, true)").statement().await?;
        Ok(id)
    })
    .await?;
    Ok(Ok(id.and_then(|id| u64::try_from(id).ok()).unwrap_or_default()))
}
