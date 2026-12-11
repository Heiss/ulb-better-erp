//! Demo set `gitlab-sync`: the department and two teams linked to GitLab
//! groups of an invented instance, a few work items of the teams as if
//! pulled from there (#19), and the pull's cursor. No GitLab is called;
//! the health check shows "not configured" until `GITLAB_URL` and its
//! token are set.

use laravel::model::create;

use crate::bundles::gitlab_sync::KEY;
use crate::bundles::gitlab_sync::models::{GitLabGroupLink, GitLabPullCursor, WorkItem};
use crate::org::unit_by_ref;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// Unit, GitLab group id, group path, level.
const LINKS: [(&str, u64, &str, &str); 3] = [
    ("Abteilung 1.1", 9001, "ulb-demo", "department"),
    ("Team 1.1.1", 9002, "ulb-demo/katalogdienste", "team"),
    ("Team 1.1.2", 9003, "ulb-demo/digitale-sammlungen", "team"),
];

/// Unit, GitLab project id, project path, issue id, iid, title, state.
const ITEMS: [(&str, u64, &str, u64, u64, &str, &str); 4] = [
    (
        "Team 1.1.1",
        9101,
        "ulb-demo/katalogdienste/katalog",
        91_001,
        1,
        "Katalogexport beschleunigen",
        "opened",
    ),
    (
        "Team 1.1.1",
        9101,
        "ulb-demo/katalogdienste/katalog",
        91_002,
        2,
        "Normdaten nachladen",
        "closed",
    ),
    (
        "Team 1.1.2",
        9102,
        "ulb-demo/digitale-sammlungen/viewer",
        91_003,
        1,
        "Viewer für Handschriften",
        "opened",
    ),
    (
        "Team 1.1.2",
        9102,
        "ulb-demo/digitale-sammlungen/viewer",
        91_004,
        2,
        "Suchindex neu aufbauen",
        "opened",
    ),
];

/// GitLab's time of the demo issues' last change.
const UPDATED: &str = "2026-11-20T08:00:00.000Z";

inventory::submit! {
    DemoSet {
        key: KEY,
        depends_on: &["core-org"],
        description: "GitLab groups linked to the department and two teams, their work items",
        seed: seed_links,
    }
}

fn seed_links(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        for (unit, group_id, group_path, level) in LINKS {
            let unit = unit_by_ref(unit)
                .await?
                .map_err(|problem| laravel::abort_with(500, problem))?;
            let linked = GitLabGroupLink::query()
                .filter(GitLabGroupLink::org_unit_id.eq(unit.id))
                .count()
                .await?;
            if linked == 0 {
                create!(GitLabGroupLink {
                    org_unit_id: unit.id,
                    group_id: group_id,
                    group_path: group_path,
                    level: level
                })
                .await?;
            }
        }
        seed_items().await
    })
}

async fn seed_items() -> laravel::Result<()> {
    for (unit, project, path, issue, iid, title, state) in ITEMS {
        let unit = unit_by_ref(unit)
            .await?
            .map_err(|problem| laravel::abort_with(500, problem))?;
        let known = WorkItem::query()
            .filter(WorkItem::gitlab_issue_id.eq(issue))
            .count()
            .await?;
        if known == 0 {
            create!(WorkItem {
                org_unit_id: unit.id,
                gitlab_project_id: project,
                gitlab_issue_id: Some(issue),
                gitlab_iid: Some(iid),
                title: title,
                state: state,
                web_url: Some(format!("https://gitlab.example.test/{path}/-/issues/{iid}")),
                gitlab_updated_at: Some(UPDATED.to_owned()),
                sync_state: "synced"
            })
            .await?;
        }
    }
    let group = LINKS[0].1;
    let cursors = GitLabPullCursor::query()
        .filter(GitLabPullCursor::group_id.eq(group))
        .count()
        .await?;
    if cursors == 0 {
        create!(GitLabPullCursor {
            group_id: group,
            updated_after: UPDATED
        })
        .await?;
    }
    Ok(())
}
