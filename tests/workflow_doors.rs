//! Bundle `workflows` closing package (#37): every command of the bundle
//! answers alike through REST and MCP, writes included. Each write runs
//! once per door on its own data, so both doors must succeed; refusals
//! are compared answer for answer. Rights and rules per command are tested
//! in `tests/workflow_engine.rs` and `tests/workflow_feedback.rs`.

mod doors;

use app::bundles::tickets::Ticket;
use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::registry;
use app::spaces::Space;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const COMMANDS: [&str; 7] = [
    "workflows.index",
    "workflows.show",
    "workflows.store",
    "workflows.versions.store",
    "workflows.bindings.update",
    "workflows.documents.show",
    "workflows.documents.transition",
];

struct Org {
    admin: User,
    member: User,
    tickets: [String; 2],
}

async fn unit(parent: Option<&OrgUnit>, key: &str, owns_services: bool) -> laravel::Result<OrgUnit> {
    let kind = create!(OrgUnitKind {
        key: key,
        label: key,
        isolated: false,
        owns_services: owns_services
    })
    .await?;
    create!(OrgUnit {
        parent_id: parent.map(|p| p.id),
        kind_id: kind.id,
        name: key
    })
    .await
}

async fn join(unit: &OrgUnit) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    create!(OrgUnitMember {
        org_unit_id: unit.id,
        user_id: user.id
    })
    .await?;
    Ok(user)
}

async fn ticket(space: &Space) -> laravel::Result<String> {
    let ticket = create!(Ticket {
        space_id: space.id,
        requester_id: None,
        requester_email: Some("leser@example.org".to_owned()),
        subject: "Bitte prüfen",
        channel: "mail",
        status: "new"
    })
    .await?;
    Ok(format!("TK-{}", ticket.id))
}

async fn org() -> laravel::Result<Org> {
    let root = unit(None, "directorate", false).await?;
    let team = unit(Some(&root), "team", true).await?;
    let admin = join(&root).await?;
    app::roles::give_root_role(app::roles::ADMINISTRATION, |_| true, admin.id, root.id).await?;
    let space = create!(Space {
        team_id: team.id,
        name: "Discovery",
        class: "V2"
    })
    .await?;
    Ok(Org {
        member: join(&team).await?,
        admin,
        tickets: [ticket(&space).await?, ticket(&space).await?],
    })
}

fn definition(done: &str) -> Value {
    json!({
        "states": [
            { "key": "open", "label": "Offen", "category": "todo" },
            { "key": "done", "label": done, "category": "done" }
        ],
        "initial": "open",
        "transitions": [{ "key": "finish", "label": "Erledigen", "from": ["open"], "to": "done" }]
    })
}

/// The answer through REST (`door` 0) or MCP (`door` 1).
async fn call(app: &Application, door: usize, user: &User, name: &str, input: &Value) -> (u16, Value) {
    let command = registry::command(name).unwrap_or_else(|| panic!("no command {name}"));
    if door == 0 {
        doors::rest(app, user, command, input).await
    } else {
        doors::tool(app, user, command, input).await
    }
}

#[laravel::test]
async fn every_command_answers_alike_through_rest_and_mcp(app: Application) -> laravel::Result<()> {
    let org = org().await?;
    let mut called = Vec::new();
    for door in 0..2 {
        let mut run = async |user: &User, name: &str, input: Value| {
            called.push(name.to_owned());
            call(&app, door, user, name, &input).await
        };
        let (status, created) = run(
            &org.admin,
            "workflows.store",
            json!({ "key": format!("door_{door}"), "name": "Tür", "definition": definition("Erledigt") }),
        )
        .await;
        assert_eq!(status, 201, "door {door}: {created}");
        let id = created["id"].clone();
        let (status, body) = run(
            &org.admin,
            "workflows.versions.store",
            json!({ "workflow_id": id, "definition": definition("Fertig") }),
        )
        .await;
        assert_eq!(status, 201, "door {door}: {body}");
        let (status, body) = run(
            &org.admin,
            "workflows.bindings.update",
            json!({ "artifact_type": "TK", "workflow_id": id }),
        )
        .await;
        assert_eq!(status, 200, "door {door}: {body}");
        let (status, body) = run(&org.member, "workflows.index", json!({})).await;
        assert_eq!(status, 200, "door {door}: {body}");
        let (status, body) = run(&org.member, "workflows.show", json!({ "workflow_id": id })).await;
        assert_eq!(
            (status, &body["versions"].as_array().map(Vec::len)),
            (200, &Some(2)),
            "door {door}"
        );
        let artifact = &org.tickets[door];
        let (status, body) = run(&org.member, "workflows.documents.show", json!({ "artifact": artifact })).await;
        assert_eq!(
            (status, &body["state"]["key"]),
            (200, &json!("open")),
            "door {door}: {body}"
        );
        let input = json!({ "artifact": artifact, "transition": "finish" });
        let (status, body) = run(&org.member, "workflows.documents.transition", input).await;
        assert_eq!(
            (status, &body["state"]["label"]),
            (200, &json!("Fertig")),
            "door {door}: {body}"
        );
    }
    called.sort();
    called.dedup();
    let mut all = COMMANDS.map(str::to_owned).to_vec();
    all.sort();
    assert_eq!(called, all, "every command ran on both doors");

    // Refusals answer alike: a member may not write workflows, and a
    // finished document has no transition left.
    for (name, input) in [
        (
            "workflows.store",
            json!({ "key": "nope", "name": "Nein", "definition": definition("X") }),
        ),
        (
            "workflows.bindings.update",
            json!({ "artifact_type": "TK", "workflow_id": 1 }),
        ),
        (
            "workflows.documents.transition",
            json!({ "artifact": org.tickets[0], "transition": "finish" }),
        ),
        ("workflows.documents.show", json!({ "artifact": "TK-0" })),
    ] {
        let (status, body) = call(&app, 0, &org.member, name, &input).await;
        assert!(status >= 400, "{name}: {body}");
        let (mcp_status, mcp_body) = call(&app, 1, &org.member, name, &input).await;
        assert_eq!((status, &body["message"]), (mcp_status, &mcp_body["message"]), "{name}");
    }
    Ok(())
}

#[test]
fn the_list_names_every_command_of_the_bundle() {
    let mut registered: Vec<&str> = registry::commands()
        .iter()
        .filter(|command| command.bundle == "workflows")
        .map(|command| command.name)
        .collect();
    registered.sort_unstable();
    let mut listed = COMMANDS.to_vec();
    listed.sort_unstable();
    assert_eq!(registered, listed, "a new command joins COMMANDS and the parity test");
}
