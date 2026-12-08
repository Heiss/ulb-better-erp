//! Operator commands for the organisation: the console is the only door
//! that makes the first manager, because the API needs one to change
//! anything (#7), until roles (#9) bring an operator role.

use laravel::console::{Console, command};
use laravel::model::{create, update};

use super::{OrgUnit, OrgUnitMember};
use crate::identity::account::normalize_email;
use crate::models::User;

/// The unit named by `reference`: its id, or its exact name if exactly one
/// unit has it. The error text is for the operator.
///
/// # Errors
///
/// A database error.
pub async fn unit_by_ref(reference: &str) -> laravel::Result<Result<OrgUnit, String>> {
    if let Ok(id) = reference.parse::<u64>() {
        return Ok(OrgUnit::find(id).await?.ok_or_else(|| format!("no unit with id {id}")));
    }
    let mut units = OrgUnit::query().filter(OrgUnit::name.eq(reference)).get().await?;
    Ok(match units.len() {
        1 => Ok(units.remove(0)),
        0 => Err(format!("no unit named `{reference}`")),
        _ => Err(format!("several units are named `{reference}`; use the id")),
    })
}

/// Add an account to an organisation unit, optionally as its manager.
#[command("org:join")]
pub async fn org_join(
    /// The account's email address.
    email: String,
    /// The unit: id or its exact, unique name.
    unit: String,
    /// Make the account a manager of the unit and everything below it.
    #[arg(long)]
    manages: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = normalize_email(&email);
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("no account for `{email}`"));
        return Ok(1);
    };
    let unit = match unit_by_ref(&unit).await? {
        Ok(unit) => unit,
        Err(problem) => {
            console.error(problem);
            return Ok(1);
        }
    };
    super::locked(async || {
        let existing = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(unit.id) & OrgUnitMember::user_id.eq(user.id))
            .first()
            .await?;
        match existing {
            Some(mut member) => {
                update!(member { manages: manages }).await?;
            }
            None => {
                create!(OrgUnitMember {
                    org_unit_id: unit.id,
                    user_id: user.id,
                    manages: manages
                })
                .await?;
            }
        }
        Ok(())
    })
    .await?;
    let role = if manages { "manager" } else { "member" };
    console.success(format!("`{email}` is {role} of `{}` ({}).", unit.name, unit.id));
    Ok(0)
}
