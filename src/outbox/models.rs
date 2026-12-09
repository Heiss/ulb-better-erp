use laravel::model::model;
use laravel::time::Timestamp;

/// One recorded side effect. `status` is a `ulb_core::outbox::Status`
/// name; `available_at` is the next attempt while pending and the end of
/// the lease while running.
#[model(table = "outbox_entries")]
pub struct OutboxEntry {
    pub id: u64,
    pub kind: String,
    pub dedupe_key: String,
    pub payload: String,
    pub status: String,
    pub attempts: i32,
    pub available_at: Timestamp,
    pub last_error: Option<String>,
    pub delivered_at: Option<Timestamp>,
    pub failed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
