//! Operator commands for backups (`okf/ops/demo-and-maintenance.md`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::db::Migrations;

use super::{expired, list, pg, verify};

/// Where backups go unless `--dir` says otherwise; in the image
/// `/app/storage/backups`, a volume in Compose.
pub const DEFAULT_DIR: &str = "storage/backups";

/// Takes a backup into `dir`, then removes the oldest beyond `keep`.
/// Returns the new backup's path; prints what it did.
///
/// # Errors
///
/// A database or file error.
pub async fn take(dir: &Path, keep: usize, console: &mut Console) -> laravel::Result<PathBuf> {
    let started = Instant::now();
    let (path, manifest) = pg::create(dir).await?;
    let rows: u64 = manifest.tables.iter().map(|table| table.rows).sum();
    console.success(format!(
        "Backup {}: {} tables, {rows} rows, {} files, {} migrations, checked, {} ms.",
        path.display(),
        manifest.tables.len(),
        manifest.files.len(),
        manifest.migrations.len(),
        started.elapsed().as_millis()
    ));
    let names: Vec<String> = list(dir)
        .map_err(|error| laravel::abort_with(500, error.to_string()))?
        .iter()
        .filter_map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
        .collect();
    for name in expired(&names, keep) {
        let old = dir.join(&name);
        std::fs::remove_dir_all(&old)
            .map_err(|error| laravel::abort_with(500, format!("{}: {error}", old.display())))?;
        console.line(format!("Removed {name} (keeping the newest {keep})."));
    }
    Ok(path)
}

/// Back up the database: a consistent snapshot of every table, checked
/// after writing; files readable by their owner only.
#[command("backup:create")]
pub async fn backup_create(
    /// Directory of the backups.
    #[arg(long, default_value = DEFAULT_DIR)]
    dir: PathBuf,
    /// How many backups to keep, the new one included (at least 1).
    #[arg(long, default_value_t = 7)]
    keep: usize,
    console: &mut Console,
) -> laravel::Result<u8> {
    if keep == 0 {
        console.error("`--keep` is at least 1.");
        return Ok(1);
    }
    take(&dir, keep, console).await?;
    Ok(0)
}

/// Check a backup: every table file against its row count and checksum.
#[command("backup:verify")]
pub async fn backup_verify(
    /// The backup directory.
    path: PathBuf,
    migrations: Inject<Migrations>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match verify(&path) {
        Ok(manifest) => {
            let known: BTreeSet<&str> = migrations.by_name().into_keys().collect();
            let rows: u64 = manifest.tables.iter().map(|table| table.rows).sum();
            console.success(format!(
                "{}: intact, {} tables, {rows} rows, taken {} by version {}.",
                path.display(),
                manifest.tables.len(),
                manifest.created_at,
                manifest.app_version
            ));
            let backup: BTreeSet<&str> = manifest.migrations.iter().map(String::as_str).collect();
            if backup == known {
                console.line("This version can restore it.");
            } else {
                console.warn("Its migrations differ from this version's: restore it with the version that made it.");
            }
            Ok(0)
        }
        Err(problems) => {
            for problem in problems.lines() {
                console.error(problem);
            }
            Ok(1)
        }
    }
}

/// List the backups in a directory, oldest first.
#[command("backup:list")]
pub async fn backup_list(
    /// Directory of the backups.
    #[arg(long, default_value = DEFAULT_DIR)]
    dir: PathBuf,
    console: &mut Console,
) -> laravel::Result<u8> {
    let found = list(&dir).map_err(|error| laravel::abort_with(500, error.to_string()))?;
    if found.is_empty() {
        console.line(format!("No backups in {}.", dir.display()));
    }
    for path in found {
        match pg::manifest_of(&path) {
            Ok(manifest) => {
                let rows: u64 = manifest.tables.iter().map(|table| table.rows).sum();
                console.line(format!(
                    "{}  {}  version {}  {} tables  {rows} rows",
                    path.display(),
                    manifest.created_at,
                    manifest.app_version,
                    manifest.tables.len()
                ));
            }
            Err(error) => console.warn(format!("{}: {error}", path.display())),
        }
    }
    Ok(0)
}

/// Restore a backup into an empty database that `migrate:safe` of this
/// version prepared. Never overwrites rows; one transaction.
#[command("backup:restore")]
pub async fn backup_restore(
    /// The backup directory.
    path: PathBuf,
    migrations: Inject<Migrations>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let known: BTreeSet<&str> = migrations.by_name().into_keys().collect();
    match pg::restore(&path, &known).await {
        Ok(restored) => {
            console.success(format!(
                "Restored {}: {} tables, {} rows, {} files.",
                path.display(),
                restored.tables,
                restored.rows,
                restored.files
            ));
            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}
