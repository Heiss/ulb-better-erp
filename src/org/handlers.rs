//! JSON handlers under `/api/org`. Every check runs on the server against
//! the tree loaded inside the request (`okf/architecture/organisation.md`):
//! reading the chart needs a sign-in, reading members and releases follows
//! `OrgTree::can_see`, every change needs a managing membership
//! (`OrgTree::can_manage`) and runs under the organisation write lock.

use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;

use super::{
    OrgUnit, OrgUnitKind, OrgUnitMember, OrgUnitShare, load_tree, locked, rejected, require_manager, units_of,
};
use crate::models::User;

#[laravel::input(fills = OrgUnitKind)]
#[validate(authenticated)]
pub struct NewKind {
    #[validate(required, regex(r"\A[a-z0-9-]{4,32}\z"), unique(OrgUnitKind::key))]
    pub key: String,
    #[validate(required, max_length(255))]
    pub label: String,
    pub isolated: bool,
    pub owns_services: bool,
}

pub async fn kinds_index() -> laravel::Result<Json<Vec<OrgUnitKind>>> {
    Ok(Json(OrgUnitKind::query().order_by(OrgUnitKind::id).get().await?))
}

/// Levels change how visibility works, so only managers of the root add them.
pub async fn kinds_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewKind>,
) -> laravel::Result<Created<OrgUnitKind>> {
    let kind = locked(async || {
        let root = load_tree().await?.root().or_abort(403)?;
        require_manager(user.id, root).await?;
        create!(OrgUnitKind { ..input }).await
    })
    .await?;
    Ok(Created(kind))
}

#[laravel::input(fills = OrgUnit)]
#[validate(authenticated)]
pub struct NewUnit {
    #[validate(required, exists(OrgUnit::id))]
    pub parent_id: u64,
    #[validate(required, exists(OrgUnitKind::id))]
    pub kind_id: u64,
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditUnit {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, exists(OrgUnit::id))]
    pub parent_id: Sometimes<u64>,
}

/// The organisation chart (names, levels, hierarchy) is intranet
/// information: every signed-in user reads all of it [D].
pub async fn units_index() -> laravel::Result<Json<Vec<OrgUnit>>> {
    Ok(Json(OrgUnit::query().order_by(OrgUnit::id).get().await?))
}

pub async fn units_show(org_unit: OrgUnit) -> Json<OrgUnit> {
    Json(org_unit)
}

/// Creates a unit below a parent the user manages. The API never creates a
/// root: the organisation itself comes from the seeder or the console.
pub async fn units_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewUnit>,
) -> laravel::Result<Created<OrgUnit>> {
    let unit = locked(async || {
        require_manager(user.id, input.parent_id).await?;
        create!(OrgUnit { ..input }).await
    })
    .await?;
    Ok(Created(unit))
}

/// Renames or moves a unit. A move needs the right on the unit and on the
/// new parent, and must keep the tree a tree.
pub async fn units_update(
    Authenticated(user): Authenticated<User>,
    mut org_unit: OrgUnit,
    Valid(input): Valid<EditUnit>,
) -> laravel::Result<Json<OrgUnit>> {
    locked(async || {
        let tree = require_manager(user.id, org_unit.id).await?;
        if let Sometimes::Present(parent_id) = input.parent_id {
            require_manager(user.id, parent_id).await?;
            tree.check_move(org_unit.id, parent_id)
                .map_err(|error| rejected(&error))?;
            update!(org_unit { parent_id: parent_id }).await?;
        }
        if let Sometimes::Present(name) = &input.name {
            update!(org_unit { name: name }).await?;
        }
        Ok(())
    })
    .await?;
    Ok(Json(org_unit))
}

/// Deletes a unit without sub-units, members or releases; never the root.
pub async fn units_destroy(Authenticated(user): Authenticated<User>, org_unit: OrgUnit) -> laravel::Result<NoContent> {
    locked(async || {
        require_manager(user.id, org_unit.id).await?;
        if org_unit.parent_id.is_none() {
            laravel::abort!(422, "the root unit cannot be deleted");
        }
        let id = org_unit.id;
        let children = OrgUnit::query().filter(OrgUnit::parent_id.eq(id)).count().await?;
        let members = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(id))
            .count()
            .await?;
        let shares = OrgUnitShare::query()
            .filter(OrgUnitShare::from_unit_id.eq(id) | OrgUnitShare::to_unit_id.eq(id))
            .count()
            .await?;
        let spaces = crate::spaces::Space::query()
            .filter(crate::spaces::Space::team_id.eq(id))
            .count()
            .await?;
        if children + members + shares + spaces > 0 {
            laravel::abort!(409, "the unit still has sub-units, members, releases or a space");
        }
        org_unit.delete().await
    })
    .await?;
    Ok(NoContent)
}

#[derive(Debug, Serialize)]
pub struct MemberView {
    pub id: u64,
    pub name: String,
    pub manages: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMember {
    #[validate(required, exists(User::id))]
    pub user_id: u64,
    #[serde(default)]
    pub manages: bool,
}

/// Who works in a unit is data of that unit: hidden (`404`) outside the
/// visibility rules, so another institute does not learn who works there.
pub async fn members_index(
    Authenticated(user): Authenticated<User>,
    org_unit: OrgUnit,
) -> laravel::Result<Json<Vec<MemberView>>> {
    let tree = load_tree().await?;
    let viewer = units_of(user.id).await?;
    laravel::abort_unless(tree.can_see(&viewer, org_unit.id), 404)?;
    let memberships = OrgUnitMember::query()
        .filter(OrgUnitMember::org_unit_id.eq(org_unit.id))
        .get()
        .await?;
    if memberships.is_empty() {
        return Ok(Json(Vec::new()));
    }
    let users = User::query()
        .filter(User::id.is_in(memberships.iter().map(|m| m.user_id).collect::<Vec<_>>()))
        .order_by(User::id)
        .get()
        .await?;
    let manages = |id: u64| memberships.iter().any(|m| m.user_id == id && m.manages);
    Ok(Json(
        users
            .into_iter()
            .map(|member| MemberView {
                manages: manages(member.id),
                id: member.id,
                name: member.name,
            })
            .collect(),
    ))
}

/// Adds a member; only a manager of the unit, and the manager flag is
/// handed on explicitly (`manages`, default `false`).
pub async fn members_store(
    Authenticated(user): Authenticated<User>,
    org_unit: OrgUnit,
    Valid(input): Valid<NewMember>,
) -> laravel::Result<Created<OrgUnitMember>> {
    let membership = locked(async || {
        require_manager(user.id, org_unit.id).await?;
        let existing = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(org_unit.id) & OrgUnitMember::user_id.eq(input.user_id))
            .count()
            .await?;
        laravel::abort_if(existing > 0, 409)?;
        create!(OrgUnitMember {
            org_unit_id: org_unit.id,
            user_id: input.user_id,
            manages: input.manages
        })
        .await
    })
    .await?;
    Ok(Created(membership))
}

pub async fn members_destroy(
    Authenticated(viewer): Authenticated<User>,
    org_unit: OrgUnit,
    user: User,
) -> laravel::Result<NoContent> {
    locked(async || {
        require_manager(viewer.id, org_unit.id).await?;
        let deleted = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(org_unit.id) & OrgUnitMember::user_id.eq(user.id))
            .delete()
            .await?;
        laravel::abort_if(deleted == 0, 404)
    })
    .await?;
    Ok(NoContent)
}

#[laravel::input(fills = OrgUnitShare)]
#[validate(authenticated)]
pub struct NewShare {
    #[validate(required, exists(OrgUnit::id))]
    pub from_unit_id: u64,
    #[validate(required, exists(OrgUnit::id))]
    pub to_unit_id: u64,
}

/// Every release whose released data the user can see: the ones their
/// units gave, the ones given to them, and those of units below them.
pub async fn shares_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<OrgUnitShare>>> {
    let tree = load_tree().await?;
    let viewer = units_of(user.id).await?;
    let shares = OrgUnitShare::query().order_by(OrgUnitShare::id).get().await?;
    Ok(Json(
        shares
            .into_iter()
            .filter(|share| tree.can_see(&viewer, share.from_unit_id))
            .collect(),
    ))
}

/// Only a manager of the data releases it (sharing between institutes only
/// by explicit release, Q12); central managers manage institutes too.
pub async fn shares_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewShare>,
) -> laravel::Result<Created<OrgUnitShare>> {
    let share = locked(async || {
        require_manager(user.id, input.from_unit_id).await?;
        let existing = OrgUnitShare::query()
            .filter(OrgUnitShare::from_unit_id.eq(input.from_unit_id) & OrgUnitShare::to_unit_id.eq(input.to_unit_id))
            .count()
            .await?;
        laravel::abort_if(existing > 0, 409)?;
        create!(OrgUnitShare { ..input }).await
    })
    .await?;
    Ok(Created(share))
}

pub async fn shares_destroy(
    Authenticated(user): Authenticated<User>,
    org_unit_share: OrgUnitShare,
) -> laravel::Result<NoContent> {
    locked(async || {
        require_manager(user.id, org_unit_share.from_unit_id).await?;
        org_unit_share.delete().await
    })
    .await?;
    Ok(NoContent)
}
