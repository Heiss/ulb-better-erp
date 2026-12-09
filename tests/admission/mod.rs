//! Admission to zone V3 by the key `zones.v3.enter` (#158), shared by
//! `tests/zones.rs` (zone N: menu entry) and `tests/zones_v3.rs` (zone V3:
//! the check on every request).
#![allow(dead_code)]

use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::roles::RoleAssignment;
use laravel::model::create;
use ulb_core::zone::ENTER_V3;

/// Name of the role the tests give; owned by the root like every role
/// that may carry the root-only key.
pub const ROLE: &str = "Zugang V3";

/// The root unit, created on first use.
pub async fn root() -> OrgUnit {
    if let Some(id) = app::org::load_tree().await.expect("tree").root() {
        return OrgUnit::find(id).await.expect("query").expect("root");
    }
    let kind = create!(OrgUnitKind {
        key: "directorate",
        label: "Direktion",
        isolated: false,
        owns_services: false
    })
    .await
    .expect("kind");
    create!(OrgUnit {
        parent_id: None::<u64>,
        kind_id: kind.id,
        name: "Organisation"
    })
    .await
    .expect("root")
}

/// A new account that is a member of the root unit.
pub async fn member() -> User {
    let root = root().await;
    let user = User::factory().create().await.expect("account");
    create!(OrgUnitMember {
        org_unit_id: root.id,
        user_id: user.id
    })
    .await
    .expect("member");
    user
}

/// Gives `user` (a member of the root) a root role holding only the key.
pub async fn admit(user: &User) {
    let root = root().await;
    app::roles::give_root_role(ROLE, |entry| entry.key == ENTER_V3, user.id, root.id)
        .await
        .expect("role");
}

/// A member of the root holding the key.
pub async fn admitted() -> User {
    let user = member().await;
    admit(&user).await;
    user
}

/// A member of the root with the role "Leitung" (every key that is not
/// root-only), as `org:join --manages` gives it.
pub async fn lead() -> User {
    let user = member().await;
    let root = root().await;
    app::roles::give_root_role(app::roles::LEAD, |entry| !entry.root_only, user.id, root.id)
        .await
        .expect("role");
    user
}

/// Takes every role assignment of `user` away.
pub async fn revoke_all(user: &User) {
    RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(user.id))
        .delete()
        .await
        .expect("revoke");
}
