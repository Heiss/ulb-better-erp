//! Zone N's read-only account for zone V3 (#159, design point 3 of
//! `okf/architecture/zones.md`): `zone:reader-token` issues a token for a
//! technical account; with it, every `GET` command answers and every other
//! command is refused with `403`, through REST and MCP alike. The V3 side
//! is tested in `tests/zones_v3.rs`.
#![cfg(not(feature = "zone-v3"))]

use app::identity::account::AccountKind;
use app::models::User;
use app::registry::reader::{ZoneReaderToken, issue};
use app::registry::{self, BundleEntry, Call, Command, CommandFuture, CommandSpace, Method, SpaceFuture, SpaceOf};
use laravel::http::Method as HttpMethod;
use laravel::testing::prelude::*;
use serde_json::Value;

mod doors;
use doors::{MODERN, mcp_request};

const BUNDLE: &str = "reader-fixture";
const EMAIL: &str = "zone-v3@technical.example.test";

inventory::submit! {
    BundleEntry { key: BUNDLE, depends_on: &[], description: "Fixture of tests/zone_reader.rs" }
}

fn schema() -> Value {
    json!({
        "type": "object",
        "properties": { "item": { "type": "integer" } },
        "required": ["item"],
        "additionalProperties": false,
    })
}

inventory::submit! {
    Command {
        bundle: BUNDLE, name: "reader_fixture.show", method: Method::Get, path: "/api/reader-fixture/{item}",
        status: 200, description: "Show", input_schema: schema, run: caller,
    }
}
inventory::submit! {
    Command {
        bundle: BUNDLE, name: "reader_fixture.store", method: Method::Post, path: "/api/reader-fixture/{item}",
        status: 201, description: "Store", input_schema: schema, run: caller,
    }
}

// Fixture items lie in no space (#205).
inventory::submit! { CommandSpace { command: "reader_fixture.show", space: SpaceOf::Object(no_space) } }
inventory::submit! { CommandSpace { command: "reader_fixture.store", space: SpaceOf::Object(no_space) } }

fn no_space(_call: &Call) -> SpaceFuture<'_> {
    Box::pin(async { Ok(None) })
}

/// Answers with the caller, so a test sees whose rights ran.
fn caller(call: Call) -> CommandFuture {
    Box::pin(async move { Ok(json!({ "caller": call.user.id })) })
}

async fn token() -> String {
    issue(EMAIL, "Zone V3").await.expect("database").expect("issued")
}

async fn reader() -> User {
    User::first_where(User::email.eq(EMAIL))
        .await
        .expect("database")
        .expect("technical account")
}

fn http_method(method: Method) -> HttpMethod {
    match method {
        Method::Get => HttpMethod::GET,
        Method::Post => HttpMethod::POST,
        Method::Put => HttpMethod::PUT,
        Method::Patch => HttpMethod::PATCH,
        Method::Delete => HttpMethod::DELETE,
    }
}

/// Calls `command`'s REST route with `token`; every path parameter is 1.
async fn rest(app: &Application, token: &str, command: &Command) -> (u16, Value) {
    let path = ulb_core::registry::path_params(command.path)
        .into_iter()
        .fold(command.path.to_owned(), |path, param| {
            path.replace(&format!("{{{param}}}"), "1")
        });
    let request = app
        .request(http_method(command.method), path)
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/json");
    let response = if command.method.reads_query() {
        request.await
    } else {
        request.json(json!({})).await
    };
    let body = if response.text().is_empty() {
        Value::Null
    } else {
        response.json()
    };
    (response.status().as_u16(), body)
}

async fn mcp(app: &Application, token: &str, method: &str, name: Option<&str>, params: Value) -> Value {
    let mut request = app
        .post("/mcp")
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", MODERN)
        .header("mcp-method", method);
    if let Some(name) = name {
        request = request.header("mcp-name", name);
    }
    let response = request.json(mcp_request(1, method, params)).await;
    assert_eq!(response.status().as_u16(), 200, "{}", response.text());
    response.json()
}

#[laravel::test]
async fn the_token_reads_with_get_and_runs_as_the_technical_account(app: Application) {
    let token = token().await;
    let reader = reader().await;
    assert_eq!(reader.account_kind(), AccountKind::Technical);
    let show = registry::command("reader_fixture.show").expect("fixture");
    assert_eq!(rest(&app, &token, show).await, (200, json!({ "caller": reader.id })));
}

/// The path the Compose smoke reads from zone V3 (`zone:n-api
/// /api/org/kinds` in the CI job "Docker image", #213) answers a fresh
/// reader account without roles, so the smoke fails only on the way to N.
#[laravel::test]
async fn the_path_of_the_compose_smoke_answers_a_fresh_reader(app: Application) {
    let token = token().await;
    let kinds = registry::command("org.kinds.index").expect("core command");
    assert_eq!(kinds.path, "/api/org/kinds");
    let (status, body) = rest(&app, &token, kinds).await;
    assert_eq!(status, 200, "{body}");
    let workflow = std::fs::read_to_string(".github/workflows/ci.yml").expect("workflow");
    assert!(
        workflow.contains("zone:n-api /api/org/kinds"),
        "the smoke reads another path"
    );
}

#[laravel::test]
async fn every_other_method_is_refused_on_both_doors(app: Application) {
    let token = token().await;
    let writes: Vec<&Command> = registry::commands()
        .into_iter()
        .filter(|command| command.method != Method::Get)
        .collect();
    assert!(writes.len() > 1, "the fixture and the core have commands that write");
    for command in writes {
        let (status, body) = rest(&app, &token, command).await;
        assert_eq!(status, 403, "{} {}: {body}", command.method.as_str(), command.path);
        let params = json!({ "name": command.name, "arguments": { "item": 1 } });
        let body = mcp(&app, &token, "tools/call", Some(command.name), params).await;
        assert_eq!(body["result"]["isError"], true, "{}: {body}", command.name);
        assert_eq!(body["result"]["structuredContent"]["status"], 403, "{}", command.name);
    }
}

#[laravel::test]
async fn mcp_lists_only_get_commands_for_the_token(app: Application) {
    let token = token().await;
    let body = mcp(&app, &token, "tools/list", None, json!({})).await;
    let names: Vec<&str> = body["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"reader_fixture.show"), "{names:?}");
    for name in &names {
        let command = registry::command(name).expect("listed tools are commands");
        assert_eq!(command.method, Method::Get, "{name}");
    }
    let params = json!({ "name": "reader_fixture.show", "arguments": { "item": 1 } });
    let body = mcp(&app, &token, "tools/call", Some("reader_fixture.show"), params).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
}

#[laravel::test]
async fn the_same_account_is_read_only_without_the_token_too(app: Application) {
    let _ = token().await;
    let store = registry::command("reader_fixture.store").expect("fixture");
    let input = json!({ "item": 1 }).as_object().cloned().unwrap_or_default();
    let refused = registry::execute(store, reader().await, input.clone()).await;
    assert_eq!(
        refused.map_err(|error| (error.status().as_u16(), error.to_string())),
        Err((
            403,
            "read-only account: `reader_fixture.store` is not a GET command".to_owned()
        ))
    );
    let staff = User::factory().create().await.unwrap();
    let ran = registry::execute(store, staff.clone(), input).await.ok();
    assert_eq!(ran, Some(json!({ "caller": staff.id })));
    // A session of a technical account does not even reach the commands.
    app.post("/api/reader-fixture/1")
        .acting_as(&reader().await)
        .json(json!({}))
        .await
        .assert_redirect();
}

#[laravel::test]
async fn wrong_renewed_and_disabled_tokens_are_guests(app: Application) {
    let show = registry::command("reader_fixture.show").expect("fixture");
    let old = token().await;
    let new = token().await;
    assert_ne!(old, new);
    assert_eq!(
        rest(&app, &old, show).await.0,
        401,
        "a renewed token replaces the old one"
    );
    assert_eq!(rest(&app, &new, show).await.0, 200);
    assert_eq!(rest(&app, "short", show).await.0, 401);
    assert_eq!(rest(&app, &"x".repeat(48), show).await.0, 401);
    let mut reader = reader().await;
    laravel::model::update!(reader {
        disabled_at: laravel::now()
    })
    .await
    .unwrap();
    assert_eq!(rest(&app, &new, show).await.0, 401, "disabled account");
}

#[laravel::test]
async fn only_the_hash_is_stored(_app: Application) {
    let token = token().await;
    let row = ZoneReaderToken::first_where(ZoneReaderToken::user_id.eq(reader().await.id))
        .await
        .unwrap()
        .expect("row");
    assert_eq!(row.token_hash, ulb_core::zone::reader::token_hash(&token));
    assert_ne!(row.token_hash, token);
}

#[laravel::test]
async fn the_console_issues_tokens_only_for_technical_accounts(app: Application) {
    let run = app
        .command_args(["zone:reader-token", "Zone-V3@Technical.Example.test"])
        .await;
    run.assert_successful()
        .assert_error_output_contains("Read-only token of `zone-v3@technical.example.test` issued");
    // stdout is the token alone, so `ulb zone:reader-token ... > file` makes
    // zone V3's `ZONE_N_API_TOKEN_FILE`.
    let printed = run.output().trim_end().to_owned();
    assert!(ulb_core::zone::reader::is_token(&printed), "{printed}");
    let show = registry::command("reader_fixture.show").expect("fixture");
    assert_eq!(rest(&app, &printed, show).await.0, 200);
    assert_eq!(reader().await.name, "Zone V3 (read-only)");
    let staff = User::factory().create().await.unwrap();
    app.command_args(["zone:reader-token", &staff.email])
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("is a person's account");
    assert!(
        ZoneReaderToken::first_where(ZoneReaderToken::user_id.eq(staff.id))
            .await
            .unwrap()
            .is_none()
    );
}

#[laravel::test]
async fn a_technical_account_cannot_sign_in(app: Application) {
    let _ = token().await;
    app.post("/login")
        .json(json!({ "email": EMAIL, "password": "" }))
        .await
        .assert_status(422);
    app.get("/").acting_as(&reader().await).await.assert_redirect();
}
