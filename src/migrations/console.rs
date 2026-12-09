//! `migrate:safe`: `migrate --force` under the advisory lock, after the
//! check for unknown migrations (MIG-06). The framework's migrator is not
//! public, so the command holds the lock in a transaction and runs this
//! binary's own `migrate --force` as a child process meanwhile; a second
//! `migrate:safe` waits for the lock and then finds nothing pending.

use std::collections::BTreeSet;

use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::db::{self, Migrations};

use super::MIGRATE_LOCK;

/// Run the pending migrations: one process at a time, never onto a database
/// that a newer version migrated (okf/ops/migrations.md, MIG-06).
#[command("migrate:safe")]
async fn migrate_safe(migrations: Inject<Migrations>, console: &mut Console) -> laravel::Result<u8> {
    let known: BTreeSet<&str> = migrations.by_name().into_keys().collect();
    let exe = std::env::current_exe().map_err(|error| laravel::abort_with(500, error.to_string()))?;
    let status = db::transaction(async |tx| {
        let key = MIGRATE_LOCK;
        db::query!(tx, "SELECT pg_advisory_xact_lock({key})")
            .statement()
            .await?;
        super::check(&known).await?;
        // Blocking is fine: this command does nothing else meanwhile.
        // This process already resolved `NAME_FILE` into `NAME`; the child
        // would see both and refuse to start.
        let env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
        let mut child = std::process::Command::new(&exe);
        for key in ulb_core::env_files::resolved_file_vars(&env) {
            child.env_remove(key);
        }
        let status = child
            .args(["migrate", "--force"])
            .status()
            .map_err(|error| laravel::abort_with(500, format!("migrate: {error}")))?;
        Ok(status)
    })
    .await;
    match status {
        Ok(status) if status.success() => Ok(0),
        Ok(status) => {
            console.error(format!("migrate failed: {status}"));
            Ok(1)
        }
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}
