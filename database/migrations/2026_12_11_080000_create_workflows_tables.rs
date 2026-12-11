//! The workflow engine for documents (#38, bundle `workflows`, WF-01,
//! `okf/architecture/workflows.md`): workflows with their versions, which
//! artifact type runs on which workflow, and each document's state with
//! its history. New tables; existing data is not touched. Accounts are
//! disabled, never deleted (#8), so the references to `users` restrict.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflows", |table| {
            table.id();
            table.string("key").length(48).unique();
            table.string("name").length(80);
            table.foreign_id("created_by").references("users").restrict_on_delete();
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("workflow_versions", |table| {
            table.id();
            // A version is never changed or deleted: a change is a new version.
            table.foreign_id("workflow_id").references("workflows").restrict_on_delete();
            table.big_integer("version");
            table.jsonb("definition");
            table.foreign_id("created_by").references("users").restrict_on_delete();
            table.timestamps();

            table.unique(["workflow_id", "version"]);
        })
        .await?;
    tx.schema()
        .create("workflow_bindings", |table| {
            table.id();
            // The prefix of an artifact type, such as `TK`; one workflow per type.
            table.string("artifact_type").length(16).unique();
            table.foreign_id("workflow_id").references("workflows").restrict_on_delete();
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("workflow_documents", |table| {
            table.id();
            // The artifact's ID, such as `TK-3`; one state per artifact.
            table.string("artifact").length(40).unique();
            // The version the document started on; it stays on it.
            table.foreign_id("workflow_version_id").references("workflow_versions").restrict_on_delete();
            table.string("state").length(48);
            table.foreign_id("assignee_id").nullable().references("users").restrict_on_delete();
            table.string("resolution").length(80).nullable();
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("workflow_transitions", |table| {
            table.id();
            table.foreign_id("workflow_document_id").references("workflow_documents").restrict_on_delete();
            table.string("transition").length(48);
            table.string("from_state").length(48);
            table.string("to_state").length(48);
            table.foreign_id("actor_id").references("users").restrict_on_delete();
            table.text("comment").nullable();
            table.timestamps();

            table.index(["workflow_document_id", "id"]);
        })
        .await?;
    tx.query("ALTER TABLE workflow_versions ADD CONSTRAINT workflow_versions_positive CHECK (version >= 1)")
        .statement()
        .await?;
    Ok(())
}
