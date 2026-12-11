//! Work items stored in GitLab (#19, GRD-07, GRD-08, GRD-09,
//! `okf/architecture/gitlab-sync.md`). New tables; existing data is not
//! touched.
//!
//! * `work_items`: the platform's read model of the GitLab issues of the
//!   linked teams. The id is the number of `WI-<id>`. A row created in the
//!   platform waits (`pending`) until the outbox created its issue; the
//!   GitLab ids stay empty until then. One row per GitLab issue. Deleting
//!   the owning unit deletes its rows; the issues stay in GitLab.
//! * `gitlab_pull_cursors`: per root group, GitLab's `updated_at` from
//!   which the next pull of changed issues starts.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("work_items", |table| {
            table.id();
            table.foreign_id("org_unit_id").references("org_units").cascade_on_delete();
            table.big_integer("gitlab_project_id");
            table.big_integer("gitlab_issue_id").nullable().unique();
            table.big_integer("gitlab_iid").nullable();
            table.string("title").length(255);
            table.string("state").length(16);
            table.string("web_url").length(2048).nullable();
            table.string("gitlab_updated_at").length(40).nullable();
            table.string("sync_state").length(16);
            table.timestamps();

            table.index(["org_unit_id"]);
        })
        .await?;
    for constraint in [
        "ALTER TABLE work_items ADD CONSTRAINT work_items_state_known CHECK (state IN ('opened', 'closed'))",
        "ALTER TABLE work_items ADD CONSTRAINT work_items_sync_state_known \
         CHECK (sync_state IN ('pending', 'synced', 'failed'))",
        "ALTER TABLE work_items ADD CONSTRAINT work_items_synced_has_issue \
         CHECK (sync_state <> 'synced' OR gitlab_issue_id IS NOT NULL)",
    ] {
        tx.query(constraint).statement().await?;
    }
    tx.schema()
        .create("gitlab_pull_cursors", |table| {
            table.id();
            table.big_integer("group_id").unique();
            table.string("updated_after").length(40);
            table.timestamps();
        })
        .await?;
    Ok(())
}
