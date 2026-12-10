//! The runtime role's rights (#147, WI-04, `okf/ops/database-roles.md`).
//! The application connects with a login role that is a member of
//! `ulb_runtime` and owns nothing, so it cannot `DROP TRIGGER`, disable the
//! append-only trigger of `artifact_events` or drop a table; only the
//! migrating account (the owner) can.
//!
//! * `ulb_runtime` reads and writes every table, except: `artifact_events`
//!   only `SELECT` and `INSERT`; `migrations` only `SELECT` (the start
//!   check reads it). It uses every sequence.
//! * Default privileges of the migrating account give the same to every
//!   later table and sequence; a later append-only table revokes `UPDATE`
//!   and `DELETE` in its own migration (test
//!   `the_runtime_role_holds_exactly_its_rights_on_every_table`).
//! * The role was created by `add_artifact_events_redaction` when the
//!   migrating account may create roles, else by the deployment; without it
//!   this migration fails, so the application never runs without a
//!   restricted role by accident.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DO $$ BEGIN
           IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'ulb_runtime') THEN
             RAISE EXCEPTION 'role ulb_runtime is missing: create it (NOLOGIN) before migrating, see okf/ops/database-roles.md';
           END IF;
         END $$",
    )
    .statement()
    .await?;
    for statement in [
        "GRANT USAGE ON SCHEMA public TO ulb_runtime",
        "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO ulb_runtime",
        "GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA public TO ulb_runtime",
        "REVOKE UPDATE, DELETE, TRUNCATE ON artifact_events FROM ulb_runtime",
        "REVOKE INSERT, UPDATE, DELETE, TRUNCATE ON migrations FROM ulb_runtime",
        "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO ulb_runtime",
        "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT, UPDATE ON SEQUENCES TO ulb_runtime",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
