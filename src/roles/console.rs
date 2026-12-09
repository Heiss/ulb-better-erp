//! Operator command for the first administrator. Without it a fresh
//! installation has nobody who may define or assign roles.

use std::collections::BTreeSet;

use laravel::console::{Console, command};
use laravel::model::create;
use laravel::prelude::*;

use super::{PermissionEntry, Role, RoleAssignment, RolePermission, permissions};
use crate::models::User;
use crate::org::{OrgUnitMember, load_tree, locked};

/// Name of the role `roles:bootstrap` creates and keeps complete.
pub const ADMINISTRATION: &str = "Administration";

/// Name of the role `org:join --manages` gives: every declared key that is
/// not root-only, owned by the root, so it can be given for any unit.
pub const LEAD: &str = "Leitung";

/// Gives `user_id` the role `name` (owned by the root, created if missing,
/// completed with the keys `include` accepts) for `unit`. Operator path of
/// the console: no rights check, the operator is trusted. Call it under
/// the organisation lock.
///
/// # Errors
///
/// A database error; `500` when the organisation has no root.
pub async fn give_root_role(
    name: &str,
    include: impl Fn(&PermissionEntry) -> bool,
    user_id: u64,
    unit: u64,
) -> laravel::Result<()> {
    let root = load_tree().await?.root().or_abort(500)?;
    let role = match Role::query()
        .filter(Role::org_unit_id.eq(root) & Role::name.eq(name))
        .first()
        .await?
    {
        Some(role) => role,
        None => {
            create!(Role {
                org_unit_id: root,
                name: name
            })
            .await?
        }
    };
    let held: BTreeSet<String> = super::permissions_of(role.id).await?;
    for entry in permissions().into_iter().filter(|entry| include(entry)) {
        if !held.contains(entry.key) {
            create!(RolePermission {
                role_id: role.id,
                permission: entry.key
            })
            .await?;
        }
    }
    let assigned = RoleAssignment::query()
        .filter(
            RoleAssignment::role_id.eq(role.id)
                & RoleAssignment::user_id.eq(user_id)
                & RoleAssignment::org_unit_id.eq(unit),
        )
        .count()
        .await?;
    if assigned == 0 {
        create!(RoleAssignment {
            role_id: role.id,
            user_id: user_id,
            org_unit_id: unit
        })
        .await?;
    }
    Ok(())
}

/// Make a person administrator of the whole organisation: role
/// "Administration" with every declared permission, owned by the root,
/// assigned for the root; adds the person to the root unit if needed.
/// Running it again adds permissions declared since.
#[command("roles:bootstrap")]
pub async fn bootstrap(
    /// E-mail address of an existing account.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::query().filter(User::email.eq(email.as_str())).first().await? else {
        console.error(format!("no account with the e-mail address `{email}`"));
        return Ok(1);
    };
    let done = locked(async || {
        let Some(root) = load_tree().await?.root() else {
            return Ok(false);
        };
        let member = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(root) & OrgUnitMember::user_id.eq(user.id))
            .count()
            .await?;
        if member == 0 {
            create!(OrgUnitMember {
                org_unit_id: root,
                user_id: user.id
            })
            .await?;
        }
        give_root_role(ADMINISTRATION, |_| true, user.id, root).await?;
        Ok(true)
    })
    .await?;
    if done {
        console.success(format!(
            "{email} administers the organisation (role `{ADMINISTRATION}`)."
        ));
        Ok(0)
    } else {
        console.error("the organisation has no root unit yet; run the seeder `organisation` or create it first");
        Ok(1)
    }
}
