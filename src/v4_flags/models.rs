//! The stored flag (#116). Model only: the rules are in
//! `ulb_core::FlagState`, the information class in `classes.rs`.

use laravel::model::model;
use laravel::time::Timestamp;

/// The flag of one artifact: `state` is `flagged` or `deleted`; a clear
/// artifact has no row.
#[model(table = "v4_flags")]
pub struct V4Flag {
    pub id: u64,
    pub artifact_prefix: String,
    pub artifact_number: u64,
    pub state: String,
    pub flagged_by: u64,
    pub decided_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One step of the flag with its actor and Laravel's time; only inserted.
#[model(table = "v4_flag_audits")]
pub struct V4FlagAudit {
    pub id: u64,
    pub artifact_prefix: String,
    pub artifact_number: u64,
    pub action: String,
    pub actor_id: u64,
    pub class: Option<String>,
    pub recorded_at: Timestamp,
}
