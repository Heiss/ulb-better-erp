//! Operator commands for the organisation. The console trusts its
//! operator; rights through the API come from roles (#9).

use laravel::console::{Console, command};
use laravel::model::create;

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

/// Makes `user_id` a member of `unit` (kept if it is one already); with
/// `manages` it also gets the role "Leitung" for the unit. Used by
/// `org:join` and `load:accounts`.
///
/// # Errors
///
/// A database error.
pub async fn join(unit: &OrgUnit, user_id: u64, manages: bool) -> laravel::Result<()> {
    super::locked(async || {
        let existing = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(unit.id) & OrgUnitMember::user_id.eq(user_id))
            .first()
            .await?;
        if existing.is_none() {
            create!(OrgUnitMember {
                org_unit_id: unit.id,
                user_id: user_id
            })
            .await?;
        }
        if manages {
            crate::roles::give_root_role(crate::roles::LEAD, |entry| !entry.root_only, user_id, unit.id).await?;
        }
        Ok(())
    })
    .await
}

/// Add an account to an organisation unit; with `--manages` it also gets
/// the role "Leitung" (every key that is not root-only) for the unit.
#[command("org:join")]
pub async fn org_join(
    /// The account's email address.
    email: String,
    /// The unit: id or its exact, unique name.
    unit: String,
    /// Give the account the role "Leitung" for the unit and everything below.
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
    join(&unit, user.id, manages).await?;
    let role = if manages { "lead" } else { "member" };
    console.success(format!("`{email}` is {role} of `{}` ({}).", unit.name, unit.id));
    Ok(0)
}
