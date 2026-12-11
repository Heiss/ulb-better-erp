//! RCH-02 for person fields in the history (#208): a type declares the
//! fields of its state that name persons; `events.history` shows such a
//! value only to viewers who may see that person, as for the actor (#163,
//! #207). The fixture type `RPF` exists only in this test binary: every
//! account sees `RPF-<n>`, owned by unit `<n>`. The pure rules are tested
//! in `src/events/log/persons_tests.rs`.

use app::events::log::owners::OwnedType;
use app::events::log::persons::{HIDDEN, PersonFieldError, PersonFields};
use app::events::log::{self, AppendError};
use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::references::{ArtifactType, Badge, Lookup, ResolveFuture};
use app::roles::{Role, RoleAssignment, RolePermission};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use ulb_core::InformationClass;
use ulb_core::events::{Actor, GITLAB, NewEvent, PLATFORM};
use ulb_core::registry::CORE;

mod doors;

const PEOPLE: &str = "org.people.view";

inventory::submit! {
    ArtifactType { prefix: "RPF", bundle: CORE, label: "Artefakt mit Zuständigen", class: InformationClass::V2, resolve: everyone }
}

inventory::submit! {
    OwnedType { prefix: "RPF", owner: |number| Box::pin(async move { Ok(Some(number)) }) }
}

// `owner_unit` names a unit, not a person.
inventory::submit! {
    PersonFields { prefix: "RPF", fields: &["assignee", "reviewers"], not_persons: &["owner_unit"] }
}

fn everyone(lookup: Lookup) -> ResolveFuture {
    Box::pin(async move {
        Ok(lookup
            .numbers
            .into_iter()
            .map(|number| {
                let badge = Badge {
                    title: format!("Aufgabe {number}"),
                    summary: String::new(),
                    url: format!("/fixtures/rpf/{number}"),
                    class: InformationClass::V2,
                    space: None,
                };
                (number, badge)
            })
            .collect())
    })
}

async fn unit(parent: Option<&OrgUnit>, name: &str) -> laravel::Result<OrgUnit> {
    let kind = create!(OrgUnitKind {
        key: name.to_lowercase(),
        label: name,
        isolated: false,
        owns_services: false
    })
    .await?;
    create!(OrgUnit {
        parent_id: parent.map(|p| p.id),
        kind_id: kind.id,
        name: name
    })
    .await
}

async fn member(unit: &OrgUnit) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    create!(OrgUnitMember {
        org_unit_id: unit.id,
        user_id: user.id
    })
    .await?;
    Ok(user)
}

async fn give(owner: &OrgUnit, user: &User, scope: &OrgUnit, keys: &[&str]) -> laravel::Result<()> {
    let role = create!(Role {
        org_unit_id: owner.id,
        name: format!("Role {}", user.id)
    })
    .await?;
    for key in keys {
        create!(RolePermission {
            role_id: role.id,
            permission: *key
        })
        .await?;
    }
    create!(RoleAssignment {
        role_id: role.id,
        user_id: user.id,
        org_unit_id: scope.id
    })
    .await?;
    Ok(())
}

/// Root, division, department, team; who looks at the team's artifact.
struct Org {
    team: OrgUnit,
    /// Member of the team; the assignee.
    worker: User,
    /// Another member of the team.
    colleague: User,
    /// Holds `org.people.view` in the department.
    head: User,
    /// Holds `org.people.view` at the root.
    admin: User,
    /// Member of the division without `org.people.view`.
    division: User,
    /// Plain member of the department above the team.
    department_member: User,
    /// Member of another division.
    stranger: User,
}

async fn org() -> laravel::Result<Org> {
    let root = unit(None, "Root").await?;
    let division = unit(Some(&root), "Division").await?;
    let department = unit(Some(&division), "Department").await?;
    let team = unit(Some(&department), "Team").await?;
    let elsewhere = unit(Some(&root), "Elsewhere").await?;
    let head = member(&department).await?;
    give(&root, &head, &department, &[PEOPLE]).await?;
    let admin = member(&root).await?;
    give(&root, &admin, &root, &[PEOPLE]).await?;
    Ok(Org {
        worker: member(&team).await?,
        colleague: member(&team).await?,
        division: member(&division).await?,
        department_member: member(&department).await?,
        stranger: member(&elsewhere).await?,
        head,
        admin,
        team,
    })
}

impl Org {
    /// Who sees the team's persons, and who does not.
    fn viewers(&self) -> [(&User, bool); 6] {
        [
            (&self.worker, true),
            (&self.colleague, true),
            (&self.head, true),
            (&self.admin, true),
            (&self.division, false),
            (&self.department_member, false),
        ]
    }
}

fn reference(unit: &OrgUnit) -> String {
    format!("RPF-{}", unit.id)
}

fn change(unit: &OrgUnit, before: Value, after: Value) -> NewEvent {
    NewEvent {
        artifact: reference(unit).parse().expect("valid ID"),
        actor: Actor::System,
        action: "assignee.changed".to_owned(),
        source: PLATFORM.to_owned(),
        occurred_at_ms: None,
        external_id: None,
        scope: None,
        before: Some(before),
        after: Some(after),
    }
}

#[derive(Clone, Copy, Debug)]
enum Door {
    Rest,
    Mcp,
}

/// The newest event of the history of the team's artifact, as `viewer`
/// gets it through `door`.
async fn newest(app: &Application, door: Door, viewer: &User, unit: &OrgUnit) -> Value {
    let command = app::registry::command("events.history").expect("registered");
    let input = json!({ "reference": reference(unit) });
    let (status, body) = match door {
        Door::Rest => doors::rest(app, viewer, command, &input).await,
        Door::Mcp => doors::tool(app, viewer, command, &input).await,
    };
    assert_eq!(status, 200, "{door:?} {}: {body}", viewer.name);
    body["events"][0].clone()
}

/// The acceptance test of #208: the division sees that the assignee
/// changed, not who was assigned; the department head and the team see
/// who. A person field names nobody to a viewer who may not see them,
/// also inside a list, and the other fields stay.
#[laravel::test]
async fn the_division_sees_the_change_but_not_the_assignee(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let stranger = &org.stranger;
    log::append(change(
        &org.team,
        json!({ "title": "Katalog", "assignee": null, "reviewers": [] }),
        json!({ "title": "Katalog", "assignee": org.worker.id, "reviewers": [org.colleague.id, stranger.id] }),
    ))
    .await?
    .expect("valid event");
    for door in [Door::Rest, Door::Mcp] {
        for (viewer, sees) in org.viewers() {
            let event = newest(&app, door, viewer, &org.team).await;
            let who = format!("{door:?} {}: {event}", viewer.name);
            assert_eq!(event["fields"], json!(["assignee", "reviewers"]), "{who}");
            assert_eq!(event["values_hidden"], json!(false), "{who}");
            assert_eq!(event["after"]["title"], json!("Katalog"), "{who}");
            assert_eq!(event["before"]["assignee"], Value::Null, "{who}");
            let (assignee, reviewer) = if sees {
                (json!(org.worker.id), json!(org.colleague.id))
            } else {
                (json!(HIDDEN), json!(HIDDEN))
            };
            assert_eq!(event["after"]["assignee"], assignee, "{who}");
            // Only the root's holder of `org.people.view` sees the person
            // of the other division.
            let other = if viewer.id == org.admin.id {
                json!(stranger.id)
            } else {
                json!(HIDDEN)
            };
            assert_eq!(event["after"]["reviewers"], json!([reviewer, other]), "{who}");
        }
    }
    let event = newest(&app, Door::Rest, stranger, &org.team).await;
    assert_eq!(event["after"]["reviewers"], json!([HIDDEN, stranger.id]));
    Ok(())
}

/// An external name in a person field follows the actor rules of #207:
/// unlinked, it is named to who sees the owning unit's persons; linked,
/// to who sees the linked account.
#[laravel::test]
async fn an_external_name_in_a_person_field_follows_the_actor_rules(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let event = NewEvent {
        source: GITLAB.to_owned(),
        actor: Actor::External("bot".to_owned()),
        occurred_at_ms: Some(laravel::now().timestamp().as_millisecond() - 1_000),
        external_id: Some("rpf-1".to_owned()),
        ..change(&org.team, json!({ "reviewers": [] }), json!({ "reviewers": ["jdoe"] }))
    };
    log::append(event).await?.expect("valid event");
    for (viewer, sees) in org.viewers() {
        let event = newest(&app, Door::Rest, viewer, &org.team).await;
        let expected = if sees { json!(["jdoe"]) } else { json!([HIDDEN]) };
        assert_eq!(event["after"]["reviewers"], expected, "{}: {event}", viewer.name);
    }
    log::identities::link(GITLAB, "jdoe", org.worker.id)
        .await?
        .expect("valid link");
    for (viewer, sees) in org.viewers() {
        let event = newest(&app, Door::Mcp, viewer, &org.team).await;
        let expected = if sees { json!(["jdoe"]) } else { json!([HIDDEN]) };
        assert_eq!(event["after"]["reviewers"], expected, "{}: {event}", viewer.name);
    }
    // Linked to a person of the division, the team no longer sees who.
    log::identities::link(GITLAB, "jdoe", org.division.id)
        .await?
        .expect("valid link");
    let event = newest(&app, Door::Rest, &org.colleague, &org.team).await;
    assert_eq!(event["after"]["reviewers"], json!([HIDDEN]));
    let event = newest(&app, Door::Rest, &org.division, &org.team).await;
    assert_eq!(event["after"]["reviewers"], json!(["jdoe"]));
    Ok(())
}

/// The class behind #208: a bundle that stores a person under a field it
/// did not declare, or puts something else than persons into a person
/// field, cannot append the event, so no undeclared person reaches the
/// history.
#[laravel::test]
async fn an_undeclared_person_or_a_malformed_person_field_is_not_stored(_app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for (field, value) in [
        ("reporter", json!(1)),
        ("created_by", json!(1)),
        ("assignedTo", json!("x")),
    ] {
        let refused = log::append(change(&org.team, json!({}), json!({ field: value }))).await?;
        assert_eq!(
            refused.map(|_| ()),
            Err(AppendError::PersonField(PersonFieldError::Undeclared {
                prefix: "RPF".to_owned(),
                field: field.to_owned()
            })),
            "{field}"
        );
    }
    for value in [json!({ "id": 1 }), json!(true), json!(-1), json!([[1]]), json!(1.5)] {
        let refused = log::append(change(
            &org.team,
            json!({ "assignee": null }),
            json!({ "assignee": value }),
        ))
        .await?;
        assert_eq!(
            refused.map(|_| ()),
            Err(AppendError::PersonField(PersonFieldError::Value {
                prefix: "RPF".to_owned(),
                field: "assignee".to_owned()
            })),
            "{value}"
        );
    }
    // Declared as not a person.
    log::append(change(
        &org.team,
        json!({ "owner_unit": 1 }),
        json!({ "owner_unit": 2 }),
    ))
    .await?
    .expect("valid event");
    // A type without a declaration cannot name persons either.
    let refused = log::append(NewEvent {
        artifact: format!("ORG-{}", org.team.id).parse().expect("valid ID"),
        ..change(&org.team, json!({}), json!({ "assignee": org.worker.id }))
    })
    .await?;
    assert!(matches!(refused, Err(AppendError::PersonField(_))), "{refused:?}");
    Ok(())
}

#[test]
fn every_person_fields_declaration_is_sound() {
    assert_eq!(log::persons::problems(), Vec::<String>::new());
    assert!(log::persons::of("RPF").is_some());
}
