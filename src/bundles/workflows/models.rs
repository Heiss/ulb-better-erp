//! The stored rows of the bundle `workflows` (#38). Models only: the rules
//! are in `ulb_bundle_workflows`, the information classes in `mod.rs`.

use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// A workflow: its key and name; its definitions are its versions.
#[model(table = "workflows")]
pub struct Workflow {
    pub id: u64,
    pub key: String,
    pub name: String,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One version of a workflow; never changed after it is stored.
#[model(table = "workflow_versions")]
pub struct WorkflowVersion {
    pub id: u64,
    pub workflow_id: u64,
    pub version: u64,
    pub definition: Json<Value>,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Which workflow the documents of an artifact type start on.
#[model(table = "workflow_bindings")]
pub struct WorkflowBinding {
    pub id: u64,
    pub artifact_type: String,
    pub workflow_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The workflow state of one artifact (a document).
#[model(table = "workflow_documents")]
pub struct WorkflowDocument {
    pub id: u64,
    pub artifact: String,
    pub workflow_version_id: u64,
    pub state: String,
    pub assignee_id: Option<u64>,
    pub resolution: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One transition a document went through.
#[model(table = "workflow_transitions")]
pub struct WorkflowTransition {
    pub id: u64,
    pub workflow_document_id: u64,
    pub transition: String,
    pub from_state: String,
    pub to_state: String,
    pub actor_id: u64,
    pub comment: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
