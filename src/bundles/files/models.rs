//! The stored file rows (#33). Model only: the rules are in
//! `ulb_bundle_files`, the information class in `mod.rs`.

use laravel::model::model;
use laravel::time::Timestamp;

/// One file of a space; its bytes live in the file store under
/// `ulb_bundle_files::storage_path(space_id, id)`.
#[model(table = "space_files")]
pub struct SpaceFile {
    pub id: u64,
    pub space_id: u64,
    pub name: String,
    pub size: u64,
    pub content_type: String,
    pub origin: String,
    pub uploaded_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
