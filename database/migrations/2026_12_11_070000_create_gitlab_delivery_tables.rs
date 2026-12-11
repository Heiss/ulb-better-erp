//! Merge requests, pipelines and environments of work items (#20, ANF-02,
//! WI-10, `okf/architecture/gitlab-sync.md`). New tables; existing data is
//! not touched. Copies of what GitLab shows, refreshed by GitLab's webhooks
//! and by the polling fallback:
//!
//! * `gitlab_merge_requests`: the merge requests GitLab relates to a work
//!   item's issue, with the latest pipeline; deleting the work item
//!   deletes them.
//! * `gitlab_environments`: every environment of a project, review apps
//!   included.
//! * `gitlab_refreshes`: when a subject (`item:<n>`, `project:<id>`) was
//!   last tried (`attempted_at`, the fallback takes the oldest first, so a
//!   subject GitLab keeps refusing cannot hold its place) and last read
//!   (`refreshed_at`, empty until a read succeeds).

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gitlab_merge_requests", |table| {
            table.id();
            table.foreign_id("work_item_id").references("work_items").cascade_on_delete();
            table.big_integer("project_id");
            table.big_integer("merge_request_id");
            table.big_integer("iid");
            table.string("title").length(255);
            table.string("state").length(16);
            table.string("source_branch").length(255);
            table.string("web_url").length(2048);
            table.big_integer("pipeline_id").nullable();
            table.string("pipeline_status").length(32).nullable();
            table.string("pipeline_web_url").length(2048).nullable();
            table.timestamps();

            table.unique(["work_item_id", "merge_request_id"]);
            table.index(["project_id", "iid"]);
        })
        .await?;
    tx.schema()
        .create("gitlab_environments", |table| {
            table.id();
            table.big_integer("project_id");
            table.big_integer("environment_id").unique();
            table.string("name").length(255);
            table.string("state").length(16);
            table.string("tier").length(32).nullable();
            table.string("external_url").length(2048).nullable();
            table.timestamps();

            table.index(["project_id"]);
        })
        .await?;
    tx.schema()
        .create("gitlab_refreshes", |table| {
            table.id();
            table.string("subject").length(64).unique();
            table.timestamp("attempted_at");
            table.timestamp("refreshed_at").nullable();
            table.timestamps();
        })
        .await?;
    Ok(())
}
