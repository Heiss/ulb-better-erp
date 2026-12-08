//! Append-only event log per artifact (#12, WI-04,
//! `okf/architecture/event-log.md`). A new table; existing data is not
//! touched. A trigger refuses every UPDATE, DELETE and TRUNCATE, so no
//! query of the application changes history. DDL by the table's owner
//! (DROP or DISABLE TRIGGER) is not stopped by it: that needs a database
//! role without ownership (`okf/architecture/event-log.md`, [U]).
//! `(source, external_id)` is unique, so a repeated sync stores one
//! change of GitLab once.
//! `actor_id` has no foreign key: the log outlives a deleted account and
//! a cascade would be an UPDATE the trigger refuses.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("artifact_events", |table| {
            table.id();
            table.string("artifact_prefix").length(6);
            table.big_integer("artifact_number");
            table.big_integer("actor_id").nullable();
            table.string("actor_name").length(255).nullable();
            table.string("action").length(64);
            table.string("source").length(32);
            table.string("external_id").length(128).nullable();
            table.timestamp("occurred_at");
            table.timestamp("recorded_at");
            table.jsonb("before").nullable();
            table.jsonb("after").nullable();
            table.jsonb("fields");

            table.index(["artifact_prefix", "artifact_number", "id"]);
            table.index(["source", "occurred_at"]);
            table.unique(["source", "external_id"]);
        })
        .await?;
    tx.query(
        "CREATE FUNCTION artifact_events_append_only() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN RAISE EXCEPTION 'artifact_events is append-only' USING ERRCODE = 'restrict_violation'; END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER artifact_events_no_change BEFORE UPDATE OR DELETE ON artifact_events \
         FOR EACH ROW EXECUTE FUNCTION artifact_events_append_only()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER artifact_events_no_truncate BEFORE TRUNCATE ON artifact_events \
         FOR EACH STATEMENT EXECUTE FUNCTION artifact_events_append_only()",
    )
    .statement()
    .await?;
    Ok(())
}
