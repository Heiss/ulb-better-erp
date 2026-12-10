//! The operator's view of the outbox over REST and MCP (#152), the same as
//! `outbox:failed` and `outbox:retry` on the console. Guarded by the
//! root-only key `core.outbox.manage` (roles, #9): `403` without it.

use serde::Serialize;
use serde_json::json;

use super::{OutboxEntry, failed, retry};
use crate::models::User;
use crate::org::load_tree;
use crate::registry::{Call, Command, CommandFuture, Method, to_json};
use crate::roles::PermissionEntry;

const CORE: &str = ulb_core::registry::CORE;

/// The key that lets an operator see and retry failed entries.
pub const MANAGE: &str = "core.outbox.manage";

inventory::submit! {
    PermissionEntry {
        key: MANAGE,
        root_only: true,
        description: "See failed outbox entries and retry them (only on roles of the root unit).",
    }
}

/// A failed entry as the operator sees it: what the console shows. The
/// payload stays out, since it may carry personal data of the side effect
/// (a mail's addressee).
#[derive(Debug, Serialize)]
pub struct FailedEntry {
    pub id: u64,
    pub kind: String,
    pub dedupe_key: String,
    pub attempts: i32,
    pub last_error: Option<String>,
    pub failed_at: Option<String>,
}

impl From<OutboxEntry> for FailedEntry {
    fn from(entry: OutboxEntry) -> Self {
        Self {
            id: entry.id,
            kind: entry.kind,
            dedupe_key: entry.dedupe_key,
            attempts: entry.attempts,
            last_error: entry.last_error,
            failed_at: entry.failed_at.map(|at| at.to_string()),
        }
    }
}

/// `403` unless `user` holds [`MANAGE`] on the root unit.
async fn require_manage(user: &User) -> laravel::Result<()> {
    let tree = load_tree().await?;
    let root = tree
        .root()
        .ok_or_else(|| laravel::abort_with(403, "no organisation yet"))?;
    crate::roles::actor(user.id)
        .await?
        .require(&tree, MANAGE, root)
        .map_err(|error| crate::roles::refused(&error))
}

inventory::submit! {
    Command {
        bundle: CORE, name: "core.outbox.failed", method: Method::Get, path: "/api/outbox/failed", status: 200,
        description: "Lists the failed outbox entries, newest first. Needs core.outbox.manage at the root.",
        input_schema: || json!({ "type": "object" }),
        run: failed_index,
    }
}
fn failed_index(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let entries: Vec<FailedEntry> = failed().await?.into_iter().map(FailedEntry::from).collect();
        to_json(entries)
    })
}

inventory::submit! {
    Command {
        bundle: CORE, name: "core.outbox.retry", method: Method::Post, path: "/api/outbox/{entry_id}/retry",
        status: 200,
        description: "Retries a failed outbox entry with the full schedule. Needs core.outbox.manage at the root.",
        input_schema: || json!({
            "type": "object",
            "properties": { "entry_id": { "type": "integer", "minimum": 1 } },
            "required": ["entry_id"],
        }),
        run: retry_entry,
    }
}
fn retry_entry(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let id = call.id("entry_id")?;
        OutboxEntry::find(id)
            .await?
            .ok_or_else(|| laravel::abort_with(404, format!("no outbox entry {id}")))?;
        match retry(id).await? {
            Ok(()) => Ok(json!({ "id": id, "status": "pending" })),
            Err(problem) => Err(laravel::abort_with(422, problem)),
        }
    })
}
