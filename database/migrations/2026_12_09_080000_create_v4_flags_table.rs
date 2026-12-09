//! Flag "möglicherweise V4" (#116, SEC-06, `okf/architecture/zones.md`).
//! A new table; existing data is not touched. One row per flagged or
//! deleted artifact; a clear artifact has no row, so lowering removes it.
//! The steps themselves are kept in the event log (`artifact_events`).
//! `flagged_by` and `decided_by` have no foreign key, like the event log:
//! the flag outlives a deleted account.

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
    Ok(())
}
