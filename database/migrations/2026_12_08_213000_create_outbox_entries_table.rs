//! Outbox of side effects (#14, `okf/architecture/outbox.md`). One row per
//! dedupe key; the index serves the claim query of the delivery job.
//! A new table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("outbox_entries", |table| {
            table.id();
            table.string("kind").length(64);
            table.string("dedupe_key").length(191).unique();
            table.long_text("payload");
            table.string("status").length(16);
            table.integer("attempts").default(0);
            table.timestamp("available_at");
            table.text("last_error").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamp("failed_at").nullable();
            table.timestamps();

            table.index(["status", "available_at"]);
        })
        .await
}
