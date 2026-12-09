//! Scope of an event at the time it happened (#148,
//! `okf/architecture/event-log.md`): only whoever may see that scope sees
//! the event's values. A new nullable column; ALTER TABLE does not fire the
//! append-only trigger, and no stored row changes (events recorded before
//! have no scope).

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("artifact_events", |table| {
            table.string("scope").length(64).nullable();
        })
        .await
}
