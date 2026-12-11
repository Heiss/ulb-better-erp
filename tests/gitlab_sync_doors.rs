//! Bundle gitlab-sync, follow-up of the closing package (#17): every
//! command of the bundle answers alike on REST and MCP, also when it
//! succeeds and changes something. GitLab is the fake of
//! `tests/fake_gitlab`, one per test.

use std::collections::BTreeSet;

use app::bundles::gitlab_sync::models::GitLabGroupLink;
use app::models::User;
use app::org::OrgUnit;
use app::registry::Command;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

mod admission;
mod doors;
mod fake_gitlab;

const BUNDLE: &str = "gitlab-sync";

/// A fake GitLab of the test's own with the structure and the recorded
/// issues of the pull.
fn with_gitlab() -> Application {
    fake_gitlab::fresh(&["healthy", "work_items"])
}

fn command(name: &str) -> &'static Command {
    app::registry::command(name).unwrap_or_else(|| panic!("{name} is registered"))
}

/// The value with every scalar replaced by its JSON type and every array
/// cut to its first element: what both doors must agree on when they
/// create different objects.
fn shape(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(map.iter().map(|(key, value)| (key.clone(), shape(value))).collect()),
        Value::Array(items) => Value::Array(items.first().map(shape).into_iter().collect()),
        Value::Null => json!("null"),
        Value::Bool(_) => json!("bool"),
        Value::Number(_) => json!("number"),
        Value::String(_) => json!("string"),
    }
}

/// Runs `name` on REST with `rest_input` and on MCP with `mcp_input`;
/// asserts the same status and, for a success, the same shape (different
/// objects) or the same body (the same object); records `name`.
async fn alike(
    app: &Application,
    user: &User,
    covered: &mut BTreeSet<&'static str>,
    name: &'static str,
    rest_input: &Value,
    mcp_input: &Value,
) -> (Value, Value) {
    let (rest_status, rest_body) = doors::rest(app, user, command(name), rest_input).await;
    let (mcp_status, mcp_body) = doors::tool(app, user, command(name), mcp_input).await;
    assert_eq!(rest_status, mcp_status, "{name}: REST {rest_body} MCP {mcp_body}");
    assert!(rest_status < 300, "{name} succeeds: {rest_body}");
    if rest_input == mcp_input && command(name).method == app::registry::Method::Get {
        assert_eq!(rest_body, mcp_body, "{name}");
    } else {
        assert_eq!(
            shape(&rest_body),
            shape(&mcp_body),
            "{name}: REST {rest_body} MCP {mcp_body}"
        );
    }
    covered.insert(name);
    (rest_body, mcp_body)
}

async fn unit(parent: &OrgUnit, name: &str) -> OrgUnit {
    create!(OrgUnit {
        parent_id: Some(parent.id),
        kind_id: parent.kind_id,
        name: name
    })
    .await
    .expect("unit")
}

/// The department IT linked to the root group `ulb/it`; its teams Web
/// (group 11) and Data (group 12) not yet linked.
async fn department() -> (OrgUnit, OrgUnit, OrgUnit) {
    let root = admission::root().await;
    let department = unit(&root, "IT").await;
    let web = unit(&department, "Web").await;
    let data = unit(&department, "Daten").await;
    create!(GitLabGroupLink {
        org_unit_id: department.id,
        group_id: 10_u64,
        group_path: "ulb/it",
        level: "department"
    })
    .await
    .expect("link");
    (department, web, data)
}

async fn operator() -> User {
    let user = admission::member().await;
    let root = admission::root().await;
    app::roles::give_root_role(
        "GitLab-Betrieb",
        |entry| entry.key == "gitlab_sync.manage",
        user.id,
        root.id,
    )
    .await
    .expect("role");
    user
}

fn number(view: &Value) -> u64 {
    view["number"].as_u64().unwrap_or_else(|| panic!("no number in {view}"))
}

fn issue(project: u64, number: u64, iid: u64, title: &str) -> Value {
    json!({
        "id": 60_000 + number, "iid": iid, "project_id": project, "title": title, "state": "opened",
        "description": format!("<!-- ulb:WI-{number} -->"),
        "web_url": format!("https://git.example.test/ulb/it/web/p{project}/-/issues/{iid}"),
        "created_at": "2026-11-20T08:00:00.000Z", "updated_at": "2026-11-20T08:00:00.000Z",
        "author": { "id": 40, "username": "ulb-platform", "name": "Platform Bot" },
    })
}

/// Answers GitLab's search and create for work item `wi` in `project`, so
/// the outbox can deliver it.
fn gitlab_takes(gitlab: &fake_gitlab::FakeGitLab, project: u64, wi: u64, iid: u64, title: &str) {
    let path = format!("/api/v4/projects/{project}/issues");
    gitlab.answer(
        &format!("GET {path}?search=ulb%3AWI-{wi}&in=description&per_page=100&page=1"),
        200,
        json!([]),
    );
    gitlab.answer(&format!("POST {path}"), 201, issue(project, wi, iid, title));
}

/// Every command of the bundle, also each write, answers alike on both
/// doors. A command added to the bundle without a case here fails the last
/// assertion, so parity stays complete (acceptance criterion of #17).
#[laravel::test(app = with_gitlab)]
async fn every_command_of_the_bundle_answers_alike_on_both_doors(app: Application) {
    let gitlab = fake_gitlab::current();
    let (_, web, data) = department().await;
    let operator = operator().await;
    let writer = admission::lead().await;
    let mut covered = BTreeSet::new();
    let none = json!({});

    alike(&app, &operator, &mut covered, "gitlab_sync.health", &none, &none).await;
    let (rest, mcp) = alike(
        &app,
        &operator,
        &mut covered,
        "gitlab_sync.links.store",
        &json!({ "org_unit_id": web.id, "group_id": 11 }),
        &json!({ "org_unit_id": data.id, "group_id": 12 }),
    )
    .await;
    alike(&app, &operator, &mut covered, "gitlab_sync.structure", &none, &none).await;
    alike(
        &app,
        &operator,
        &mut covered,
        "gitlab_sync.links.destroy",
        &json!({ "link_id": rest["id"] }),
        &json!({ "link_id": mcp["id"] }),
    )
    .await;
    for (unit, group, path) in [(&web, 11_u64, "ulb/it/web"), (&data, 12, "ulb/it/data")] {
        create!(GitLabGroupLink {
            org_unit_id: unit.id,
            group_id: group,
            group_path: path,
            level: "team"
        })
        .await
        .expect("link");
    }

    let (rest, mcp) = alike(
        &app,
        &writer,
        &mut covered,
        "gitlab_sync.items.store",
        &json!({ "org_unit_id": web.id, "project_id": 101, "title": "Katalogexport" }),
        &json!({ "org_unit_id": web.id, "project_id": 102, "title": "Kommandozeile" }),
    )
    .await;
    let (first, second) = (number(&rest), number(&mcp));
    gitlab_takes(&gitlab, 101, first, 7, "Katalogexport");
    gitlab_takes(&gitlab, 102, second, 3, "Kommandozeile");
    assert_eq!(app::outbox::deliver_due(10).await.expect("delivery").done, 2);

    let item = json!({ "item_id": first });
    alike(&app, &writer, &mut covered, "gitlab_sync.items.show", &item, &item).await;
    let unit = json!({ "org_unit_id": web.id });
    alike(&app, &writer, &mut covered, "gitlab_sync.items.index", &unit, &unit).await;
    alike(&app, &writer, &mut covered, "gitlab_sync.items.delivery", &item, &item).await;
    alike(
        &app,
        &writer,
        &mut covered,
        "gitlab_sync.items.update",
        &json!({ "item_id": first, "title": "Katalogexport (neu)" }),
        &json!({ "item_id": second, "title": "Kommandozeile (neu)" }),
    )
    .await;
    alike(&app, &operator, &mut covered, "gitlab_sync.sync", &none, &none).await;

    let all: BTreeSet<&'static str> = app::registry::commands()
        .into_iter()
        .filter(|command| command.bundle == BUNDLE)
        .map(|command| command.name)
        .collect();
    assert_eq!(covered, all, "every command of {BUNDLE} has a parity case");
}
