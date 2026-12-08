//! Operator command for the first administrator. Without it a fresh
//! installation has nobody who may define or assign roles.

use std::collections::BTreeSet;

use laravel::console::{Console, command};
use laravel::model::create;

use super::{Role, RoleAssignment, RolePermission, permissions};
use crate::models::User;
use crate::org::{OrgUnitMember, load_tree, locked};

/// Name of the role `roles:bootstrap` creates and keeps complete.
pub const ADMINISTRATION: &str = "Administration";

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
        let role = match Role::query()
            .filter(Role::org_unit_id.eq(root) & Role::name.eq(ADMINISTRATION))
            .first()
            .await?
        {
            Some(role) => role,
            None => {
                create!(Role {
                    org_unit_id: root,
                    name: ADMINISTRATION
                })
                .await?
            }
        };
        let held: BTreeSet<String> = super::permissions_of(role.id).await?;
        for entry in permissions() {
            if !held.contains(entry.key) {
                create!(RolePermission {
                    role_id: role.id,
                    permission: entry.key
                })
                .await?;
            }
        }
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
        let assigned = RoleAssignment::query()
            .filter(
                RoleAssignment::role_id.eq(role.id)
                    & RoleAssignment::user_id.eq(user.id)
                    & RoleAssignment::org_unit_id.eq(root),
            )
            .count()
            .await?;
        if assigned == 0 {
            create!(RoleAssignment {
                role_id: role.id,
                user_id: user.id,
                org_unit_id: root
            })
            .await?;
        }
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
