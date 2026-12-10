//! Demo set `core-roles`: the demo administrator, as `roles:bootstrap`
//! makes one (role "Administration" for the root unit).

use laravel::model::create;
use laravel::prelude::*;

use super::{ADMINISTRATION, give_root_role};
use crate::identity::demo::{ADMIN, account};
use crate::org::{OrgUnitMember, load_tree, locked};
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

inventory::submit! {
    DemoSet {
        key: "core-roles",
        depends_on: &["core-identity", "core-org"],
        description: "Role Administration for the demo admin; Leitung comes with core-org",
        seed: seed_roles,
    }
}

fn seed_roles(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        let admin = account(ADMIN).await?;
        locked(async || {
            let root = load_tree().await?.root().or_abort(500)?;
            let member = OrgUnitMember::query()
                .filter(OrgUnitMember::org_unit_id.eq(root) & OrgUnitMember::user_id.eq(admin.id))
                .count()
                .await?;
            if member == 0 {
                create!(OrgUnitMember {
                    org_unit_id: root,
                    user_id: admin.id
                })
                .await?;
            }
            give_root_role(ADMINISTRATION, |_| true, admin.id, root).await
        })
        .await
    })
}
