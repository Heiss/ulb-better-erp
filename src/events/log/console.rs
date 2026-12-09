//! Operator command: GDPR redaction of one stored event (#149). It needs a
//! database account that may take the role `ulb_maintenance`; the runtime
//! account of a deployment may not (#147), so an operator runs it with the
//! maintenance account's `DATABASE_URL`.

use laravel::console::{Console, command};
use ulb_core::events::{Actor, Redaction};

use super::redact;

/// Replace personal data in one event of the event log with "[gelöscht]".
#[command("events:redact")]
pub async fn events_redact(
    /// The event's ID.
    event: u64,
    /// A top-level field of before/after whose value goes; repeat it.
    #[arg(long = "field")]
    fields: Vec<String>,
    /// Also blank the name of an external actor.
    #[arg(long)]
    blank_actor_name: bool,
    /// Why, such as the request's file number; no personal data.
    #[arg(long)]
    reason: String,
    /// The account that redacts; the system when left out.
    #[arg(long)]
    by: Option<u64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let request = Redaction {
        event_id: event,
        fields,
        blank_actor_name,
        reason,
        actor: by.map_or(Actor::System, Actor::Account),
    };
    match redact(request).await? {
        Ok(id) => {
            console.success(format!("Event {event} redacted; logged as event {id}."));
            Ok(0)
        }
        Err(refused) => {
            console.error(refused.to_string());
            Ok(1)
        }
    }
}
