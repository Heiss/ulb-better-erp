//! Roles defined at run time and assigned per organisation unit (#9). The
//! pure rules are tested in `crates/core/src/roles_tests.rs`; these tests
//! check that every command applies them on the server, through REST and
//! MCP alike, and red-team privilege escalation across units and
//! institutes (`okf/architecture/roles.md`).

use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::roles::{Role, RoleAssignment, RolePermission};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const MODERN: &str = "2026-07-28";
const MANAGE: &str = "core.roles.manage";
const ASSIGN: &str = "core.roles.assign";
const PEOPLE: &str = "org.people.view";
/// Fixture permissions of this test binary only, so the administrator holds
/// more than a department head even before other parts declare theirs.
const SECRET: &str = "fixture.secret.read";
const ROOT_ONLY: &str = "fixture.root.only";

inventory::submit! {
    app::roles::PermissionEntry { key: SECRET, root_only: false, description: "Fixture of tests/roles.rs" }
}
inventory::submit! {
    app::roles::PermissionEntry { key: ROOT_ONLY, root_only: true, description: "Fixture of tests/roles.rs" }
}

/// Root, a division with a department and a team, and two institutes.
struct Org {
    root: OrgUnit,
    division: OrgUnit,
    department: OrgUnit,
    team: OrgUnit,
    institute_1: OrgUnit,
    institute_1_team: OrgUnit,
    institute_2: OrgUnit,
    /// Administers the organisation (all keys at the root).
    admin: User,
    /// Manages and assigns roles in the department.
    head: User,
    /// Plain member of the team.
    worker: User,
    /// Manages and assigns roles in institute 1.
    institute_head: User,
    /// Plain member of institute 2.
    other: User,
    /// The role of `head` and `institute_head` (owned by the root).
    lead: Role,
}

async fn kind(key: &str, isolated: bool) -> laravel::Result<OrgUnitKind> {
    create!(OrgUnitKind {
        key: key,
        label: key,
        isolated: isolated,
        owns_services: false
    })
    .await
}

async fn unit(parent: Option<&OrgUnit>, kind: &OrgUnitKind, name: &str) -> laravel::Result<OrgUnit> {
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

async fn role(owner: &OrgUnit, name: &str, keys: &[&str]) -> laravel::Result<Role> {
    let role = create!(Role {
        org_unit_id: owner.id,
        name: name
    })
    .await?;
    for key in keys {
        create!(RolePermission {
            role_id: role.id,
            permission: *key
        })
        .await?;
    }
    Ok(role)
}

async fn give(role: &Role, user: &User, scope: &OrgUnit) -> laravel::Result<RoleAssignment> {
    create!(RoleAssignment {
        role_id: role.id,
        user_id: user.id,
        org_unit_id: scope.id
    })
    .await
}

fn all_keys() -> Vec<&'static str> {
    app::roles::permissions().iter().map(|entry| entry.key).collect()
}

async fn org() -> laravel::Result<Org> {
    let top = kind("directorate", false).await?;
    let division_kind = kind("division", false).await?;
    let team_kind = kind("team", false).await?;
    let institute_kind = kind("institute", true).await?;
    let root = unit(None, &top, "Organisation").await?;
    let division = unit(Some(&root), &division_kind, "Division").await?;
    let department = unit(Some(&division), &team_kind, "Department").await?;
    let team = unit(Some(&department), &team_kind, "Team").await?;
    let institute_1 = unit(Some(&root), &institute_kind, "Institute 1").await?;
    let institute_1_team = unit(Some(&institute_1), &team_kind, "Institute 1 team").await?;
    let institute_2 = unit(Some(&root), &institute_kind, "Institute 2").await?;
    let admin_role = role(&root, "Administration", &all_keys()).await?;
    let lead = role(&root, "Lead", &[MANAGE, ASSIGN, PEOPLE]).await?;
    let admin = member(&root).await?;
    give(&admin_role, &admin, &root).await?;
    let head = member(&department).await?;
    give(&lead, &head, &department).await?;
    let institute_head = member(&institute_1).await?;
    give(&lead, &institute_head, &institute_1).await?;
    Ok(Org {
        worker: member(&team).await?,
        other: member(&institute_2).await?,
        root,
        division,
        department,
        team,
        institute_1,
        institute_1_team,
        institute_2,
        admin,
        head,
        institute_head,
        lead,
    })
}

/// Which door a call goes through.
#[derive(Clone, Copy, Debug)]
enum Door {
    Rest,
    Mcp,
}

const DOORS: [Door; 2] = [Door::Rest, Door::Mcp];

/// Calls a command through one door; returns the REST status (MCP maps its
/// tool error back to it) and the body.
async fn call(app: &Application, door: Door, user: &User, name: &str, input: Value) -> (u16, Value) {
    match door {
        Door::Rest => rest(app, user, name, input).await,
        Door::Mcp => mcp(app, user, name, input).await,
    }
}

async fn rest(app: &Application, user: &User, name: &str, input: Value) -> (u16, Value) {
    let command = app::registry::command(name).unwrap_or_else(|| panic!("{name} is registered"));
    let mut rest = input.as_object().cloned().unwrap_or_default();
    let path =
        ulb_core::registry::path_params(command.path)
            .into_iter()
            .fold(command.path.to_owned(), |path, param| {
                let value = rest.remove(param).map(|v| v.to_string()).unwrap_or_default();
                path.replace(&format!("{{{param}}}"), &value)
            });
    let response = match command.method {
        app::registry::Method::Get => {
            let query: Vec<String> = rest.iter().map(|(k, v)| format!("{k}={v}")).collect();
            app.get(format!("{path}?{}", query.join("&")))
                .acting_as(user)
                .header("accept", "application/json")
                .await
        }
        app::registry::Method::Delete => {
            app.delete(path)
                .acting_as(user)
                .header("accept", "application/json")
                .await
        }
        app::registry::Method::Post => app.post(path).acting_as(user).json(Value::Object(rest)).await,
        app::registry::Method::Patch => app.patch(path).acting_as(user).json(Value::Object(rest)).await,
        app::registry::Method::Put => app.put(path).acting_as(user).json(Value::Object(rest)).await,
    };
    (response.status().as_u16(), response.json())
}

async fn mcp(app: &Application, user: &User, name: &str, input: Value) -> (u16, Value) {
    let command = app::registry::command(name).unwrap();
    let body = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {
            "name": name, "arguments": input,
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": MODERN,
                "io.modelcontextprotocol/clientCapabilities": {},
            },
        },
    });
    let response = app
        .post("/mcp")
        .acting_as(user)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", MODERN)
        .header("mcp-method", "tools/call")
        .header("mcp-name", name)
        .json(body)
        .await;
    let body: Value = response.json();
    assert_eq!(response.status().as_u16(), 200, "{body}");
    let result = &body["result"];
    if result["isError"] == true {
        let status = result["structuredContent"]["status"].as_u64().unwrap_or_default();
        return (u16::try_from(status).unwrap(), result["structuredContent"].clone());
    }
    (command.status, result["structuredContent"].clone())
}

async fn assignments_of(user: &User) -> laravel::Result<u64> {
    RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(user.id))
        .count()
        .await
}

// Catalogue ------------------------------------------------------------------

#[test]
fn the_declared_permissions_form_a_catalogue() {
    let catalogue = app::roles::catalogue().expect("valid keys, none twice");
    assert!(catalogue.get(MANAGE).is_some());
    assert!(catalogue.get(ASSIGN).is_some());
    for entry in app::roles::permissions() {
        assert!(!entry.description.is_empty(), "{} needs a description", entry.key);
    }
}

#[laravel::test]
async fn every_signed_in_account_reads_permissions_and_visible_roles(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, body) = call(&app, door, &org.worker, "core.permissions.index", json!({})).await;
        assert_eq!(status, 200, "{door:?} {body}");
        assert!(body.as_array().unwrap().iter().any(|p| p["key"] == MANAGE));
        let (status, body) = call(&app, door, &org.worker, "core.roles.index", json!({})).await;
        assert_eq!(status, 200, "{door:?}");
        let names: Vec<&str> = body
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["name"].as_str())
            .collect();
        assert_eq!(names, ["Administration", "Lead"], "{door:?}");
    }
    app.get("/api/roles").json(json!({})).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn an_institute_does_not_see_the_roles_of_another(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    role(&org.institute_1, "Institute 1 only", &[]).await?;
    for door in DOORS {
        let (_, body) = call(&app, door, &org.other, "core.roles.index", json!({})).await;
        let names: Vec<&str> = body
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["name"].as_str())
            .collect();
        assert!(!names.contains(&"Institute 1 only"), "{door:?} {names:?}");
        let (_, body) = call(&app, door, &org.institute_head, "core.roles.index", json!({})).await;
        assert!(body.to_string().contains("Institute 1 only"), "{door:?}");
    }
    Ok(())
}

// Defining roles at run time -------------------------------------------------

#[laravel::test]
async fn roles_are_created_renamed_and_deleted_at_run_time(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for (index, door) in DOORS.into_iter().enumerate() {
        let name = format!("Moderation {index}");
        let (status, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.store",
            json!({ "org_unit_id": org.department.id, "name": name, "permissions": [ASSIGN] }),
        )
        .await;
        assert_eq!(status, 201, "{door:?} {body}");
        let id = body["id"].as_u64().unwrap();
        assert_eq!(body["permissions"], json!([ASSIGN]));
        let (status, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.update",
            json!({ "role": id, "name": format!("Moderation, renamed {index}"), "permissions": [] }),
        )
        .await;
        assert_eq!(status, 200, "{door:?} {body}");
        assert_eq!(body["permissions"], json!([]));
        app.assert_database_has(
            "roles",
            json!({ "id": id, "name": format!("Moderation, renamed {index}") }),
        )
        .await;
        let (status, _) = call(&app, door, &org.head, "core.roles.destroy", json!({ "role": id })).await;
        assert_eq!(status, 200, "{door:?}");
        app.assert_database_missing("roles", json!({ "id": id })).await;
    }
    Ok(())
}

#[laravel::test]
async fn role_input_is_checked(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        for (input, expected) in [
            (
                json!({ "org_unit_id": org.root.id, "name": "a\u{7}b", "permissions": [] }),
                422,
            ),
            (
                json!({ "org_unit_id": org.root.id, "name": "x".repeat(101), "permissions": [] }),
                422,
            ),
            (
                json!({ "org_unit_id": org.root.id, "name": "", "permissions": [] }),
                422,
            ),
            (
                json!({ "org_unit_id": org.root.id, "name": "X", "permissions": ["org.invented"] }),
                422,
            ),
            (
                json!({ "org_unit_id": org.root.id, "name": "Lead", "permissions": [] }),
                409,
            ),
            (json!({ "org_unit_id": 999_999, "name": "X", "permissions": [] }), 404),
            (json!({ "org_unit_id": org.root.id, "name": "X" }), 422),
        ] {
            let (status, body) = call(&app, door, &org.admin, "core.roles.store", input.clone()).await;
            assert_eq!(status, expected, "{door:?} {input} {body}");
        }
        // Both doors trim the name alike (REST middleware or not).
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.store",
            json!({ "org_unit_id": org.root.id, "name": format!("  Trimmed {door:?} "), "permissions": [] }),
        )
        .await;
        assert_eq!(
            (status, body["name"].clone()),
            (201, json!(format!("Trimmed {door:?}"))),
            "{door:?}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn a_plain_member_defines_and_assigns_nothing(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, _) = call(
            &app,
            door,
            &org.worker,
            "core.roles.store",
            json!({ "org_unit_id": org.team.id, "name": "Mine", "permissions": [] }),
        )
        .await;
        assert_eq!(status, 403, "{door:?}");
        let (status, _) = call(
            &app,
            door,
            &org.worker,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": org.worker.id, "org_unit_id": org.team.id }),
        )
        .await;
        assert_eq!(status, 403, "{door:?}");
    }
    assert_eq!(assignments_of(&org.worker).await?, 0);
    Ok(())
}

#[laravel::test]
async fn assigning_an_unknown_person_is_refused(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": 999_999, "org_unit_id": org.team.id }),
        )
        .await;
        assert_eq!(status, 422, "{door:?} {body}");
        // Without the right, the caller learns nothing about the person.
        let (status, _) = call(
            &app,
            door,
            &org.worker,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": 999_999, "org_unit_id": org.team.id }),
        )
        .await;
        assert_eq!(status, 403, "{door:?}");
    }
    Ok(())
}

// Red team: escalation -------------------------------------------------------

#[laravel::test]
async fn nobody_creates_a_role_with_keys_they_do_not_hold(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.store",
            json!({ "org_unit_id": org.department.id, "name": "Secret", "permissions": [MANAGE, SECRET] }),
        )
        .await;
        assert_eq!(status, 403, "{door:?} {body}");
        // Root-only keys belong only to roles of the root, even for the
        // administrator.
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.store",
            json!({ "org_unit_id": org.department.id, "name": "Root lite", "permissions": [ROOT_ONLY] }),
        )
        .await;
        assert_eq!(status, 422, "{door:?} {body}");
    }
    app.assert_database_missing("roles", json!({ "name": "Secret" })).await;
    app.assert_database_missing("roles", json!({ "name": "Root lite" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn nobody_widens_a_role_they_only_partly_hold(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    // The head may manage roles but not assign; a role owned by the
    // department that they try to give the assign key.
    let narrow = role(&org.root, "Manage only", &[MANAGE]).await?;
    let user = member(&org.department).await?;
    give(&narrow, &user, &org.department).await?;
    let mine = role(&org.department, "Small", &[]).await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &user,
            "core.roles.update",
            json!({ "role": mine.id, "permissions": [ASSIGN] }),
        )
        .await;
        assert_eq!(status, 403, "{door:?} {body}");
        // Nor change the role that gives them their own rights.
        let (status, _) = call(
            &app,
            door,
            &user,
            "core.roles.update",
            json!({ "role": narrow.id, "permissions": [MANAGE, ASSIGN] }),
        )
        .await;
        assert_eq!(status, 403, "{door:?}");
    }
    assert!(app::roles::permissions_of(mine.id).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn nobody_assigns_more_than_they_hold(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let admin_role = Role::query()
        .filter(Role::name.eq("Administration"))
        .first()
        .await?
        .unwrap();
    for door in DOORS {
        // The department head tries to make the worker (and themselves)
        // administrator of the team.
        for target in [&org.worker, &org.head] {
            let (status, body) = call(
                &app,
                door,
                &org.head,
                "core.roles.assign",
                json!({ "role_id": admin_role.id, "user_id": target.id, "org_unit_id": org.team.id }),
            )
            .await;
            assert_eq!(status, 403, "{door:?} {body}");
        }
    }
    assert_eq!(assignments_of(&org.worker).await?, 0);
    assert_eq!(assignments_of(&org.head).await?, 1);
    Ok(())
}

#[laravel::test]
async fn assigning_stays_inside_the_own_scope(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let peer = member(&org.division).await?;
    for door in DOORS {
        // Allowed: the lead role for the team below.
        let (status, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": org.worker.id, "org_unit_id": org.team.id }),
        )
        .await;
        let expected = if matches!(door, Door::Rest) { 201 } else { 409 };
        assert_eq!(status, expected, "{door:?} {body}");
        // Above the own scope.
        let (status, _) = call(
            &app,
            door,
            &org.head,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": peer.id, "org_unit_id": org.division.id }),
        )
        .await;
        assert_eq!(status, 403, "{door:?}");
    }
    Ok(())
}

#[laravel::test]
async fn an_institute_cannot_reach_another_institute_or_the_centre(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        // Another institute is invisible: 404, so its existence leaks not.
        for (user, scope) in [(&org.other, &org.institute_2), (&org.worker, &org.team)] {
            let (status, body) = call(
                &app,
                door,
                &org.institute_head,
                "core.roles.assign",
                json!({ "role_id": org.lead.id, "user_id": user.id, "org_unit_id": scope.id }),
            )
            .await;
            assert_eq!(status, 404, "{door:?} {body}");
        }
        // The centre (the root) is visible to nobody below in an institute.
        let (status, _) = call(
            &app,
            door,
            &org.institute_head,
            "core.roles.store",
            json!({ "org_unit_id": org.root.id, "name": "Grab", "permissions": [] }),
        )
        .await;
        assert_eq!(status, 404, "{door:?}");
        // Inside the institute it works.
        let (status, body) = call(
            &app,
            door,
            &org.institute_head,
            "core.roles.store",
            json!({ "org_unit_id": org.institute_1_team.id, "name": format!("Team role {door:?}"), "permissions": [ASSIGN] }),
        )
        .await;
        assert_eq!(status, 201, "{door:?} {body}");
    }
    Ok(())
}

#[laravel::test]
async fn a_person_from_another_institute_cannot_be_given_a_role_here(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.assign",
            json!({ "role_id": org.lead.id, "user_id": org.other.id, "org_unit_id": org.institute_1.id }),
        )
        .await;
        assert_eq!(status, 422, "{door:?} {body}");
    }
    assert_eq!(assignments_of(&org.other).await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_role_of_an_institute_is_unusable_elsewhere(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let local = role(&org.institute_1, "Local", &[]).await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.assign",
            json!({ "role_id": local.id, "user_id": org.other.id, "org_unit_id": org.institute_2.id }),
        )
        .await;
        assert_eq!(status, 422, "{door:?} {body}");
    }
    Ok(())
}

#[laravel::test]
async fn a_lower_unit_cannot_strip_a_role_a_higher_one_gave(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let admin_role = Role::query()
        .filter(Role::name.eq("Administration"))
        .first()
        .await?
        .unwrap();
    let given = give(&admin_role, &org.worker, &org.team).await?;
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.revoke",
            json!({ "assignment": given.id }),
        )
        .await;
        assert_eq!(status, 403, "{door:?} {body}");
    }
    app.assert_database_has("role_assignments", json!({ "id": given.id }))
        .await;
    Ok(())
}

// Administrators -----------------------------------------------------------

#[laravel::test]
async fn the_last_administrator_stays(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let own = RoleAssignment::query()
        .filter(RoleAssignment::user_id.eq(org.admin.id))
        .first()
        .await?
        .unwrap();
    for door in DOORS {
        let (status, body) = call(
            &app,
            door,
            &org.admin,
            "core.roles.revoke",
            json!({ "assignment": own.id }),
        )
        .await;
        assert_eq!(status, 409, "{door:?} {body}");
        let (status, _) = call(
            &app,
            door,
            &org.admin,
            "core.roles.update",
            json!({ "role": own.role_id, "permissions": [ASSIGN] }),
        )
        .await;
        assert_eq!(status, 409, "{door:?}");
    }
    app.assert_database_has("role_assignments", json!({ "id": own.id }))
        .await;
    assert_eq!(app::roles::permissions_of(own.role_id).await?.len(), all_keys().len());
    // With a second administrator the first may step down.
    let second = member(&org.root).await?;
    let (status, body) = call(
        &app,
        Door::Rest,
        &org.admin,
        "core.roles.assign",
        json!({ "role_id": own.role_id, "user_id": second.id, "org_unit_id": org.root.id }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let (status, _) = call(
        &app,
        Door::Mcp,
        &org.admin,
        "core.roles.revoke",
        json!({ "assignment": own.id }),
    )
    .await;
    assert_eq!(status, 200);
    Ok(())
}

#[laravel::test]
async fn an_assigned_role_is_not_deleted(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    for door in DOORS {
        let (status, _) = call(
            &app,
            door,
            &org.admin,
            "core.roles.destroy",
            json!({ "role": org.lead.id }),
        )
        .await;
        assert_eq!(status, 409, "{door:?}");
    }
    Ok(())
}

// Who sees assignments (RCH-02) ---------------------------------------------

#[laravel::test]
async fn assignments_are_shown_only_to_the_holder_and_to_who_assigns_there(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let viewer_role = role(&org.root, "Viewer", &[]).await?;
    give(&viewer_role, &org.worker, &org.team).await?;
    // Members of the division (the level above): one without a right, one
    // who may assign roles there but not see persons (RCH-02).
    let division_member = member(&org.division).await?;
    let division_head = member(&org.division).await?;
    let assign_only = role(&org.root, "Assign only", &[ASSIGN]).await?;
    give(&assign_only, &division_head, &org.division).await?;
    for door in DOORS {
        let (_, body) = call(&app, door, &division_member, "core.roles.assignments.index", json!({})).await;
        assert_eq!(body, json!([]), "{door:?}: the level above sees no persons");
        let (_, body) = call(&app, door, &division_head, "core.roles.assignments.index", json!({})).await;
        assert_eq!(
            body.as_array().unwrap().len(),
            1,
            "{door:?}: only the own assignment, no persons below"
        );
        assert_eq!(body[0]["user_id"], division_head.id);
        let (_, body) = call(&app, door, &org.worker, "core.roles.assignments.index", json!({})).await;
        assert_eq!(body.as_array().unwrap().len(), 1, "{door:?}: own assignment");
        let (_, body) = call(
            &app,
            door,
            &org.head,
            "core.roles.assignments.index",
            json!({ "org_unit_id": org.team.id }),
        )
        .await;
        assert_eq!(body.as_array().unwrap().len(), 1, "{door:?}: the head assigns there");
        assert_eq!(body[0]["user_id"], org.worker.id);
        let (_, body) = call(
            &app,
            door,
            &org.institute_head,
            "core.roles.assignments.index",
            json!({}),
        )
        .await;
        assert!(
            body.as_array().unwrap().iter().all(|a| a["user_id"] != org.worker.id),
            "{door:?}: another institute sees no central persons"
        );
    }
    Ok(())
}

// Console ------------------------------------------------------------------

#[laravel::test]
async fn the_console_makes_the_first_administrator(app: Application) -> laravel::Result<()> {
    let kind = kind("directorate", false).await?;
    unit(None, &kind, "Organisation").await?;
    let user = User::factory().create().await?;
    app.command(&format!("roles:bootstrap {}", user.email))
        .await
        .assert_successful();
    // Idempotent.
    app.command(&format!("roles:bootstrap {}", user.email))
        .await
        .assert_successful();
    assert_eq!(assignments_of(&user).await?, 1);
    let tree = app::org::load_tree().await?;
    assert!(app::roles::actor(user.id).await?.administers(&tree));
    app.command("roles:bootstrap nobody@example.test")
        .await
        .assert_exit_code(1);
    Ok(())
}

#[laravel::test]
async fn the_console_needs_an_organisation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.command(&format!("roles:bootstrap {}", user.email))
        .await
        .assert_exit_code(1);
    let _ = (OrgUnit::query(), OrgUnitKind::query());
    Ok(())
}
