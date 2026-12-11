//! The ticket fixture of `tests/tickets.rs`, shared by the tests of later
//! slices of the bundle (#50): a team with its space, a member, a manager,
//! two requesters outside and a member of a unit above.
#![allow(dead_code)]

use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::roles::{Role, RoleAssignment, RolePermission};
use app::spaces::{SPACES_MANAGE, Space};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// A team with its space; a member, a member who manages the space, two
/// requesters of an institute who cannot see the space, and a member of
/// the root who sees the space but not the team's persons.
pub struct Fixture {
    pub space: Space,
    pub member: User,
    pub manager: User,
    pub requester: User,
    pub other: User,
    pub above: User,
}

pub async fn kind(key: &str, isolated: bool, owns_services: bool) -> laravel::Result<OrgUnitKind> {
    create!(OrgUnitKind {
        key: key,
        label: key,
        isolated: isolated,
        owns_services: owns_services
    })
    .await
}

pub async fn unit(parent: Option<&OrgUnit>, kind: &OrgUnitKind, name: &str) -> laravel::Result<OrgUnit> {
    create!(OrgUnit {
        parent_id: parent.map(|p| p.id),
        kind_id: kind.id,
        name: name
    })
    .await
}

pub async fn join(unit: &OrgUnit, name: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    laravel::model::update!(user { name: name }).await?;
    create!(OrgUnitMember {
        org_unit_id: unit.id,
        user_id: user.id
    })
    .await?;
    Ok(user)
}

pub async fn fixture() -> laravel::Result<Fixture> {
    let top = kind("directorate", false, false).await?;
    let team_kind = kind("team", false, true).await?;
    let institute_kind = kind("institute", true, false).await?;
    let root = unit(None, &top, "Organisation").await?;
    let team = unit(Some(&root), &team_kind, "Team Service").await?;
    let institute = unit(Some(&root), &institute_kind, "Institut").await?;
    let institute_team = unit(Some(&institute), &team_kind, "Institutsteam").await?;
    let space = create!(Space {
        team_id: team.id,
        name: "Service",
        class: "V2"
    })
    .await?;
    let manager = join(&team, "Margaret").await?;
    let role = create!(Role {
        org_unit_id: team.id,
        name: "Raumpflege"
    })
    .await?;
    create!(RolePermission {
        role_id: role.id,
        permission: SPACES_MANAGE
    })
    .await?;
    create!(RoleAssignment {
        role_id: role.id,
        user_id: manager.id,
        org_unit_id: team.id
    })
    .await?;
    Ok(Fixture {
        member: join(&team, "Ada").await?,
        manager,
        requester: join(&institute_team, "Rita").await?,
        other: join(&institute_team, "Otto").await?,
        above: join(&root, "Leitung oben").await?,
        space,
    })
}

pub fn desk_path(space: &Space) -> String {
    format!("/api/spaces/{}/tickets/desk", space.id)
}

pub fn tickets_path(space: &Space) -> String {
    format!("/api/spaces/{}/tickets", space.id)
}

pub async fn open_desk(app: &Application, f: &Fixture) {
    app.put(desk_path(&f.space))
        .acting_as(&f.manager)
        .json(json!({ "name": "IT-Service", "open": true }))
        .await
        .assert_ok();
}

/// The id of the space's desk; an id no desk has when there is none.
pub async fn desk_id(space: &Space) -> u64 {
    use app::bundles::tickets::TicketDesk;
    TicketDesk::query()
        .filter(TicketDesk::space_id.eq(space.id))
        .first()
        .await
        .unwrap()
        .map_or(999_999, |desk| desk.id)
}

pub async fn store_path(space: &Space) -> String {
    format!("/api/ticket-desks/{}/tickets", desk_id(space).await)
}

pub async fn request(app: &Application, user: &User, space: &Space, subject: &str) -> TestResponse {
    app.post(store_path(space).await)
        .acting_as(user)
        .json(json!({ "subject": subject, "body": "Bitte helfen Sie mir." }))
        .await
}

pub async fn ticket_id(app: &Application, user: &User, space: &Space, subject: &str) -> u64 {
    request(app, user, space, subject).await.assert_created().json()["id"]
        .as_u64()
        .unwrap()
}
