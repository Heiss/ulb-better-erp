//! Demo set `gitlab-sync`: the department and two teams linked to GitLab
//! groups of an invented instance. No GitLab is called; the health check
//! shows "not configured" until `GITLAB_URL` and its token are set.

use laravel::model::create;

use crate::bundles::gitlab_sync::KEY;
use crate::bundles::gitlab_sync::models::GitLabGroupLink;
use crate::org::unit_by_ref;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// Unit, GitLab group id, group path, level.
const LINKS: [(&str, u64, &str, &str); 3] = [
    ("Abteilung 1.1", 9001, "ulb-demo", "department"),
    ("Team 1.1.1", 9002, "ulb-demo/katalogdienste", "team"),
    ("Team 1.1.2", 9003, "ulb-demo/digitale-sammlungen", "team"),
];

inventory::submit! {
    DemoSet {
        key: KEY,
        depends_on: &["core-org"],
        description: "GitLab groups linked to the department and two teams",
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
        Ok(())
    })
}
