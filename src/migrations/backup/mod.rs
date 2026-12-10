//! Logical backup of the application's PostgreSQL schema, made by the
//! binary itself because the `scratch` image has no `pg_dump`
//! (`okf/ops/demo-and-maintenance.md`). A backup is a directory
//! `ulb-backup-<UTC time>` (like `pg_dump --format=directory`): one
//! gzip-compressed `COPY` text file per table and `manifest.json` with the
//! applied migrations and, per table, its columns, row count and SHA-256 of
//! the uncompressed data.
//!
//! The bytes of the default storage disk (the files bundle's store) go
//! along under `storage/`, numbered, with path, size and SHA-256 in the
//! manifest.
//!
//! * `backup:create` reads every table in one snapshot
//!   (`REPEATABLE READ, READ ONLY`), writes into `<name>.partial`, verifies
//!   it and only then renames it; older backups beyond `--keep` go.
//! * `backup:verify` re-reads every file against the manifest.
//! * `backup:restore` loads a backup into an empty database that this
//!   version migrated to exactly the backup's migrations.
//! * `migrate:safe --backup-dir` backs up before it applies migrations.

pub mod console;
pub mod pg;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Value of [`Manifest::format`]; a reader refuses any other.
pub const FORMAT: &str = "ulb-backup/1";

/// Name of the manifest file inside a backup directory.
pub const MANIFEST: &str = "manifest.json";

/// Prefix of every backup directory; retention only touches these.
pub const PREFIX: &str = "ulb-backup-";

/// Suffix of a backup still being written.
pub const PARTIAL: &str = ".partial";

/// The table the framework records migrations in; not copied, its content
/// is [`Manifest::migrations`].
pub const MIGRATIONS_TABLE: &str = "migrations";

/// What a backup holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// [`FORMAT`].
    pub format: String,
    /// Version of the binary that wrote it.
    pub app_version: String,
    /// UTC time of the snapshot, RFC 3339.
    pub created_at: String,
    /// `server_version` of PostgreSQL.
    pub server_version: String,
    /// Applied migrations, in their order.
    pub migrations: Vec<String>,
    /// Every table but [`MIGRATIONS_TABLE`], sorted by name.
    pub tables: Vec<TableEntry>,
    /// Every file of the default storage disk (the files bundle's bytes),
    /// sorted by path.
    #[serde(default)]
    pub files: Vec<FileEntry>,
}

/// One file of the storage disk in a backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// Path on the disk.
    pub path: String,
    /// Bytes.
    pub size: u64,
    /// SHA-256 of the bytes, lower-case hex.
    pub sha256: String,
    /// File name inside the backup directory ([`stored_file`]).
    pub file: String,
}

/// Folder of the storage files inside a backup directory.
pub const STORAGE: &str = "storage";

/// Name of the `index`-th storage file inside a backup: a number, so no
/// path on the disk can name a place outside the backup.
#[must_use]
pub fn stored_file(index: usize) -> String {
    format!("{STORAGE}/{index:06}.gz")
}

/// SHA-256 of `bytes`, lower-case hex.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// One table of a backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableEntry {
    /// Table name in the application schema.
    pub name: String,
    /// Copied columns in file order (generated columns are left out).
    pub columns: Vec<String>,
    /// Rows in the file.
    pub rows: u64,
    /// SHA-256 of the uncompressed `COPY` text, lower-case hex.
    pub sha256: String,
    /// File name inside the backup directory.
    pub file: String,
}

/// Running checksum and row count of one table's `COPY` text.
#[derive(Debug, Default)]
pub struct Tally {
    hasher: Sha256,
    rows: u64,
}

impl Tally {
    /// Adds a chunk of `COPY` text. Text format ends every row with a line
    /// feed and escapes line feeds inside values, so line feeds count rows.
    pub fn add(&mut self, chunk: &[u8]) {
        self.hasher.update(chunk);
        self.rows += chunk.iter().filter(|byte| **byte == b'\n').count() as u64;
    }

    /// Row count and hex checksum.
    #[must_use]
    pub fn finish(self) -> (u64, String) {
        (self.rows, hex(&self.hasher.finalize()))
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [DIGITS[usize::from(byte >> 4)], DIGITS[usize::from(byte & 0xf)]])
        .map(char::from)
        .collect()
}

/// File name of `table`'s data.
#[must_use]
pub fn data_file(table: &str) -> String {
    format!("{table}.copy.gz")
}

/// Directory name of a backup taken at `stamp` (`YYYYMMDDTHHMMSS.mmmZ`, UTC).
#[must_use]
pub fn directory_name(stamp: &str) -> String {
    format!("{PREFIX}{stamp}")
}

/// `name` quoted as a PostgreSQL identifier.
#[must_use]
pub fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The tables in an order that loads every referenced table before the
/// tables that reference it. `references` holds `(table, referenced)`
/// pairs; a table that references itself is fine (PostgreSQL checks a
/// `COPY` at the end of the statement). Ties go by name, so the order is
/// stable.
///
/// # Errors
///
/// The tables of a reference cycle, which no load order satisfies.
pub fn load_order(tables: &[String], references: &[(String, String)]) -> Result<Vec<String>, String> {
    let known: BTreeSet<&str> = tables.iter().map(String::as_str).collect();
    let mut needs: BTreeMap<&str, BTreeSet<&str>> = known.iter().map(|table| (*table, BTreeSet::new())).collect();
    for (table, referenced) in references {
        if table != referenced && known.contains(table.as_str()) && known.contains(referenced.as_str()) {
            needs.entry(table.as_str()).or_default().insert(referenced.as_str());
        }
    }
    let mut order = Vec::with_capacity(tables.len());
    while !needs.is_empty() {
        let ready: Vec<&str> = needs
            .iter()
            .filter(|(_, wanted)| wanted.is_empty())
            .map(|(table, _)| *table)
            .collect();
        if ready.is_empty() {
            let left: Vec<&str> = needs.keys().copied().collect();
            return Err(format!("foreign keys form a cycle between: {}", left.join(", ")));
        }
        for table in ready {
            needs.remove(table);
            for wanted in needs.values_mut() {
                wanted.remove(table);
            }
            order.push(table.to_owned());
        }
    }
    Ok(order)
}

/// Whether a database that recorded `target` and a binary that knows
/// `known` can take a backup of `manifest`: all three must name the same
/// migrations, so every table has the backup's columns.
///
/// # Errors
///
/// What differs, for the operator.
pub fn check_migrations(manifest: &[String], target: &[String], known: &BTreeSet<&str>) -> Result<(), String> {
    let backup: BTreeSet<&str> = manifest.iter().map(String::as_str).collect();
    let unknown: Vec<&str> = backup.difference(known).copied().collect();
    if !unknown.is_empty() {
        return Err(format!(
            "the backup has {} migration(s) this version does not know ({}); restore it with the version that made it",
            unknown.len(),
            unknown.join(", ")
        ));
    }
    let newer: Vec<&str> = known.difference(&backup).copied().collect();
    if !newer.is_empty() {
        return Err(format!(
            "this version has {} migration(s) the backup lacks ({}); restore it with the version that made it, \
             then update with migrate:safe",
            newer.len(),
            newer.join(", ")
        ));
    }
    let recorded: BTreeSet<&str> = target.iter().map(String::as_str).collect();
    if recorded != backup {
        return Err(format!(
            "the target database recorded {} migration(s), the backup {}; migrate an empty database with \
             `migrate:safe` first",
            recorded.len(),
            backup.len()
        ));
    }
    Ok(())
}

/// The backups in `names` (directory names) that retention removes so that
/// the newest `keep` stay. Only finished backups count; names sort by time.
#[must_use]
pub fn expired(names: &[String], keep: usize) -> Vec<String> {
    let mut finished: Vec<&String> = names
        .iter()
        .filter(|name| name.starts_with(PREFIX) && !name.ends_with(PARTIAL))
        .collect();
    finished.sort();
    let surplus = finished.len().saturating_sub(keep);
    finished.into_iter().take(surplus).cloned().collect()
}

/// Reads `dir/manifest.json`.
///
/// # Errors
///
/// A missing or unreadable manifest, or another format.
pub fn read_manifest(dir: &Path) -> Result<Manifest, String> {
    let path = dir.join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let manifest: Manifest = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    if manifest.format != FORMAT {
        return Err(format!(
            "{}: format `{}`, expected `{FORMAT}`",
            path.display(),
            manifest.format
        ));
    }
    Ok(manifest)
}

/// Re-reads every table file of the backup in `dir` and compares it with
/// the manifest.
///
/// # Errors
///
/// Every difference, one per line: a missing or unreadable file, another
/// row count or checksum, a file name that leaves the directory.
pub fn verify(dir: &Path) -> Result<Manifest, String> {
    let manifest = read_manifest(dir)?;
    let mut problems = Vec::new();
    for table in &manifest.tables {
        if table.file != data_file(&table.name) {
            problems.push(format!("{}: unexpected file name `{}`", table.name, table.file));
            continue;
        }
        match tally_file(&dir.join(&table.file)) {
            Ok((rows, sha)) => {
                if rows != table.rows {
                    problems.push(format!("{}: {rows} rows, manifest says {}", table.name, table.rows));
                }
                if sha != table.sha256 {
                    problems.push(format!("{}: checksum differs from the manifest", table.name));
                }
            }
            Err(error) => problems.push(format!("{}: {error}", table.name)),
        }
    }
    for (index, file) in manifest.files.iter().enumerate() {
        if file.file != stored_file(index) {
            problems.push(format!("{}: unexpected file name `{}`", file.path, file.file));
            continue;
        }
        match read_gz(&dir.join(&file.file)) {
            Ok(bytes) => {
                if bytes.len() as u64 != file.size || sha256(&bytes) != file.sha256 {
                    problems.push(format!("{}: content differs from the manifest", file.path));
                }
            }
            Err(error) => problems.push(format!("{}: {error}", file.path)),
        }
    }
    if problems.is_empty() {
        Ok(manifest)
    } else {
        Err(problems.join("\n"))
    }
}

/// The uncompressed content of a gzip file.
///
/// # Errors
///
/// An unreadable or damaged file.
pub fn read_gz(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(std::fs::File::open(path)?).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn tally_file(path: &Path) -> std::io::Result<(u64, String)> {
    let mut reader = flate2::read::GzDecoder::new(std::fs::File::open(path)?);
    let mut tally = Tally::default();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            return Ok(tally.finish());
        }
        tally.add(&buffer[..read]);
    }
}

/// The finished backups in `dir`, oldest first; none when `dir` is missing.
///
/// # Errors
///
/// An unreadable directory.
pub fn list(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() && name.starts_with(PREFIX) && !name.ends_with(PARTIAL) {
            found.push(entry.path());
        }
    }
    found.sort();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
    }

    #[test]
    fn referenced_tables_load_first_and_ties_go_by_name() {
        let tables = names(&["spaces", "org_units", "users", "org_unit_members", "audit"]);
        let refs = pairs(&[
            ("spaces", "org_units"),
            ("org_unit_members", "org_units"),
            ("org_unit_members", "users"),
            ("org_units", "org_units"),
            ("audit", "elsewhere"),
        ]);
        assert_eq!(
            load_order(&tables, &refs).unwrap(),
            ["audit", "org_units", "users", "org_unit_members", "spaces"]
        );
    }

    #[test]
    fn a_reference_cycle_is_refused() {
        let error = load_order(&names(&["a", "b", "c"]), &pairs(&[("a", "b"), ("b", "a")])).unwrap_err();
        assert_eq!(error, "foreign keys form a cycle between: a, b");
    }

    #[test]
    fn rows_are_line_feeds_across_chunks() {
        let mut tally = Tally::default();
        tally.add(b"1\tAnna\n2\tB");
        tally.add(b"en\\nzwei\n");
        let (rows, sha) = tally.finish();
        assert_eq!(rows, 2);
        let mut whole = Tally::default();
        whole.add(b"1\tAnna\n2\tBen\\nzwei\n");
        assert_eq!(whole.finish(), (2, sha));
    }

    #[test]
    fn an_empty_table_has_the_checksum_of_nothing() {
        let (rows, sha) = Tally::default().finish();
        assert_eq!(rows, 0);
        assert_eq!(sha, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn identifiers_are_quoted() {
        assert_eq!(ident("users"), "\"users\"");
        assert_eq!(ident("a\"b"), "\"a\"\"b\"");
    }

    #[test]
    fn retention_keeps_the_newest_finished_backups() {
        let all = names(&[
            "ulb-backup-20261203T000000Z",
            "ulb-backup-20261201T000000Z",
            "ulb-backup-20261204T000000Z.partial",
            "other",
            "ulb-backup-20261202T000000Z",
        ]);
        assert_eq!(expired(&all, 2), ["ulb-backup-20261201T000000Z"]);
        assert_eq!(expired(&all, 3), Vec::<String>::new());
        assert_eq!(expired(&all, 0).len(), 3);
    }

    #[test]
    fn migrations_must_match_backup_binary_and_target() {
        let known: BTreeSet<&str> = ["m1", "m2"].into_iter().collect();
        let both = names(&["m1", "m2"]);
        assert_eq!(check_migrations(&both, &both, &known), Ok(()));
        let error = check_migrations(&names(&["m1", "m2", "m3"]), &both, &known).unwrap_err();
        assert!(error.contains("does not know (m3)"), "{error}");
        let error = check_migrations(&names(&["m1"]), &names(&["m1"]), &known).unwrap_err();
        assert!(error.contains("the backup lacks (m2)"), "{error}");
        let error = check_migrations(&both, &names(&["m1"]), &known).unwrap_err();
        assert!(error.contains("migrate an empty database"), "{error}");
    }

    #[test]
    fn storage_files_are_numbered() {
        assert_eq!(stored_file(7), "storage/000007.gz");
    }

    #[test]
    fn names_of_files_and_directories() {
        assert_eq!(data_file("users"), "users.copy.gz");
        assert_eq!(directory_name("20261210T120000Z"), "ulb-backup-20261210T120000Z");
    }
}
