//! The platform's file store behind a port (#33): the bundle reads and
//! writes bytes only through [`put`] and [`get`]. Today the adapter is
//! Laravel's default storage disk (`FILESYSTEM_DISK`, the private `local`
//! disk unless set);
//! a Nextcloud adapter (WebDAV) replaces it behind the same two functions
//! without touching the bundle [V] (`okf/architecture/files.md`).

use laravel::storage;

/// Every file lies under this folder of the disk.
const ROOT: &str = "files";

fn full(path: &str) -> String {
    format!("{ROOT}/{path}")
}

/// Writes `bytes` to `path` (from `ulb_bundle_files::storage_path`).
///
/// # Errors
///
/// A store error.
pub async fn put(path: &str, bytes: Vec<u8>) -> laravel::Result<()> {
    storage::put(&full(path), bytes).await?;
    Ok(())
}

/// The bytes at `path`; `404` when the store has none.
///
/// # Errors
///
/// `404`, or a store error.
pub async fn get(path: &str) -> laravel::Result<Vec<u8>> {
    match storage::get_with_limit(&full(path), ulb_bundle_files::MAX_BYTES as u64).await {
        Ok(bytes) => Ok(bytes.to_vec()),
        Err(error) if error.is::<storage::NotFound>() => Err(laravel::abort(404)),
        Err(error) => Err(error),
    }
}
