//! The stored event (#12). Model only: the rules are in `ulb_core::events`,
//! the information class in `classes.rs`.

use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// One event of one artifact. Rows are only inserted; the database refuses
/// every change (migration `create_artifact_events_table`).
#[model(table = "artifact_events")]
pub struct ArtifactEvent {
    pub id: u64,
    pub artifact_prefix: String,
    pub artifact_number: u64,
    pub actor_id: Option<u64>,
    pub actor_name: Option<String>,
    pub action: String,
    pub source: String,
    pub external_id: Option<String>,
    pub occurred_at: Timestamp,
    pub recorded_at: Timestamp,
    pub before: Option<Json<Value>>,
    pub after: Option<Json<Value>>,
    pub fields: Json<Vec<String>>,
    pub scope: Option<String>,
}
