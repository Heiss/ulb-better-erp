//! REST handlers under `/api/org`. Every check runs on the server against
//! the tree loaded inside the request (`okf/architecture/organisation.md`):
//! reading the chart needs a sign-in, reading members and releases follows
//! `OrgTree::can_see`, every change follows `OrgTree::can_manage`.

use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;
use ulb_core::org::OrgTree;

use super::{OrgUnit, OrgUnitKind, OrgUnitMember, OrgUnitShare, load_tree, locked, rejected, units_of};
use crate::models::User;

// Levels -----------------------------------------------------------------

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

/// Levels change how visibility works, so only members of the root add them.
pub async fn kinds_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewKind>,
) -> laravel::Result<Created<OrgUnitKind>> {
    let tree = load_tree().await?;
    let viewer = units_of(user.id).await?;
    let manages_root = tree.root().is_some_and(|root| tree.can_manage(&viewer, root));
    laravel::abort_unless(manages_root, 403)?;
    Ok(Created(create!(OrgUnitKind { ..input }).await?))
}

// Units ------------------------------------------------------------------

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
    let viewer = units_of(user.id).await?;
    let unit = locked(async || {
        let tree = load_tree().await?;
        laravel::abort_unless(tree.can_manage(&viewer, input.parent_id), 403)?;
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
    let viewer = units_of(user.id).await?;
    locked(async || {
        let tree = load_tree().await?;
        laravel::abort_unless(tree.can_manage(&viewer, org_unit.id), 403)?;
        if let Sometimes::Present(parent_id) = input.parent_id {
            laravel::abort_unless(tree.can_manage(&viewer, parent_id), 403)?;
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

/// Deletes a unit that has no sub-units and no members; never the root.
pub async fn units_destroy(Authenticated(user): Authenticated<User>, org_unit: OrgUnit) -> laravel::Result<NoContent> {
    let viewer = units_of(user.id).await?;
    locked(async || {
        let tree = load_tree().await?;
        laravel::abort_unless(tree.can_manage(&viewer, org_unit.id), 403)?;
        if org_unit.parent_id.is_none() {
            laravel::abort!(422, "the root unit cannot be deleted");
        }
        let children = OrgUnit::query()
            .filter(OrgUnit::parent_id.eq(org_unit.id))
            .count()
            .await?;
        let members = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(org_unit.id))
            .count()
            .await?;
        if children > 0 || members > 0 {
            laravel::abort!(409, "the unit still has sub-units or members");
        }
        org_unit.delete().await
    })
    .await?;
    Ok(NoContent)
}

// Members ----------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct MemberView {
    pub id: u64,
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMember {
    #[validate(required, exists(User::id))]
    pub user_id: u64,
}

/// Who works in a unit is data of that unit: hidden (`404`) outside the
/// visibility rules, so another institute does not learn who works there.
pub async fn members_index(
    Authenticated(user): Authenticated<User>,
    org_unit: OrgUnit,
) -> laravel::Result<Json<Vec<MemberView>>> {
    let tree = load_tree().await?;
    require_visible(&tree, user.id, org_unit.id).await?;
    let ids = OrgUnitMember::query()
        .filter(OrgUnitMember::org_unit_id.eq(org_unit.id))
        .pluck(OrgUnitMember::user_id)
        .await?;
    let users = if ids.is_empty() {
        Vec::new()
    } else {
        User::query()
            .filter(User::id.is_in(ids))
            .order_by(User::id)
            .get()
            .await?
    };
    Ok(Json(
        users
            .into_iter()
            .map(|member| MemberView {
                id: member.id,
                name: member.name,
            })
            .collect(),
    ))
}

pub async fn members_store(
    Authenticated(user): Authenticated<User>,
    org_unit: OrgUnit,
    Valid(input): Valid<NewMember>,
) -> laravel::Result<Created<OrgUnitMember>> {
    require_managed(user.id, org_unit.id).await?;
    let existing = OrgUnitMember::query()
        .filter(OrgUnitMember::org_unit_id.eq(org_unit.id) & OrgUnitMember::user_id.eq(input.user_id))
        .count()
        .await?;
    laravel::abort_if(existing > 0, 409)?;
    Ok(Created(
        create!(OrgUnitMember {
            org_unit_id: org_unit.id,
            user_id: input.user_id
        })
        .await?,
    ))
}

pub async fn members_destroy(
    Authenticated(viewer): Authenticated<User>,
    org_unit: OrgUnit,
    user: User,
) -> laravel::Result<NoContent> {
    require_managed(viewer.id, org_unit.id).await?;
    let deleted = OrgUnitMember::query()
        .filter(OrgUnitMember::org_unit_id.eq(org_unit.id) & OrgUnitMember::user_id.eq(user.id))
        .delete()
        .await?;
    laravel::abort_if(deleted == 0, 404)?;
    Ok(NoContent)
}

// Releases ---------------------------------------------------------------

#[laravel::input(fills = OrgUnitShare)]
#[validate(authenticated)]
pub struct NewShare {
    #[validate(required, exists(OrgUnit::id))]
    pub from_unit_id: u64,
    #[validate(required, exists(OrgUnit::id))]
    pub to_unit_id: u64,
}

/// The releases whose data the user may read: given by their units or to them.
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

/// Only who manages the data releases it (sharing between institutes only
/// by explicit release, Q12).
pub async fn shares_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewShare>,
) -> laravel::Result<Created<OrgUnitShare>> {
    require_managed(user.id, input.from_unit_id).await?;
    let existing = OrgUnitShare::query()
        .filter(OrgUnitShare::from_unit_id.eq(input.from_unit_id) & OrgUnitShare::to_unit_id.eq(input.to_unit_id))
        .count()
        .await?;
    laravel::abort_if(existing > 0, 409)?;
    Ok(Created(create!(OrgUnitShare { ..input }).await?))
}

pub async fn shares_destroy(
    Authenticated(user): Authenticated<User>,
    org_unit_share: OrgUnitShare,
) -> laravel::Result<NoContent> {
    require_managed(user.id, org_unit_share.from_unit_id).await?;
    org_unit_share.delete().await?;
    Ok(NoContent)
}

// Checks -----------------------------------------------------------------

async fn require_visible(tree: &OrgTree, user_id: u64, unit: u64) -> laravel::Result<()> {
    let viewer = units_of(user_id).await?;
    laravel::abort_unless(tree.can_see(&viewer, unit), 404)
}

async fn require_managed(user_id: u64, unit: u64) -> laravel::Result<()> {
    let tree = load_tree().await?;
    let viewer = units_of(user_id).await?;
    laravel::abort_unless(tree.can_manage(&viewer, unit), 403)
}
