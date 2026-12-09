//! Flag "möglicherweise V4" (#116, SEC-06, `okf/architecture/zones.md`).
//! A new table; existing data is not touched. One row per flagged or
//! deleted artifact; a clear artifact has no row, so lowering removes it.
//! Every step is kept in `v4_flag_audits` with its actor; only the review
//! role reads it, so the artifact's public history does not name who
//! flagged. A trigger refuses UPDATE, DELETE and TRUNCATE of the audit.
//! Account columns have no foreign key, like the event log: the audit
//! outlives a deleted account.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("v4_flags", |table| {
            table.id();
            table.string("artifact_prefix").length(6);
            table.big_integer("artifact_number");
            table.string("state").length(16);
            table.big_integer("flagged_by");
            table.big_integer("decided_by").nullable();
            table.timestamps();

            // A second flag of the same artifact is refused by the database too.
            table.unique(["artifact_prefix", "artifact_number"]);
            table.index(["state", "id"]);
        })
        .await?;
    tx.query("ALTER TABLE v4_flags ADD CONSTRAINT v4_flags_state_known CHECK (state IN ('flagged', 'deleted'))")
        .statement()
        .await?;

    tx.schema()
        .create("v4_flag_audits", |table| {
            table.id();
            table.string("artifact_prefix").length(6);
            table.big_integer("artifact_number");
            table.string("action").length(32);
            table.big_integer("actor_id");
            table.string("class").length(2).nullable();
            table.timestamp("recorded_at");

            table.index(["artifact_prefix", "artifact_number", "id"]);
        })
        .await?;
    tx.query(
        "CREATE FUNCTION v4_flag_audits_append_only() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN RAISE EXCEPTION 'v4_flag_audits is append-only' USING ERRCODE = 'restrict_violation'; END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER v4_flag_audits_no_change BEFORE UPDATE OR DELETE ON v4_flag_audits \
         FOR EACH ROW EXECUTE FUNCTION v4_flag_audits_append_only()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER v4_flag_audits_no_truncate BEFORE TRUNCATE ON v4_flag_audits \
         FOR EACH STATEMENT EXECUTE FUNCTION v4_flag_audits_append_only()",
    )
    .statement()
    .await?;
    Ok(())
}
