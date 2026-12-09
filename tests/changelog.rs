//! The changelog view with reasons (#175, CHG-02 to CHG-06) over the page,
//! REST and MCP. The data is this build's `CHANGELOG.md`, `VERSION` and
//! `changes/`; the parsing itself is tested in `src/changelog/parse.rs`.

use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

const MODERN: &str = "2026-07-28";

async fn user() -> User {
    User::factory().create().await.unwrap()
}

/// Every fragment of `changes/` of this checkout, as the build embedded it.
fn fragment_count() -> usize {
    std::fs::read_dir("changes")
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md") && name != "README.md")
        .count()
}

fn entries(version: &Value) -> Vec<Value> {
    version["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["entries"].as_array().unwrap().clone())
        .collect()
}

#[laravel::test]
async fn rest_lists_every_fragment_with_its_reason_as_the_coming_version(app: Application) {
    let response = app
        .get("/api/changelog")
        .acting_as(&user().await)
        .header("accept", "application/json")
        .await;
    assert_eq!(response.status().as_u16(), 200);
    let body: Value = response.json();
    let versions = body["versions"].as_array().unwrap();
    if fragment_count() == 0 {
        // A release build: no coming version.
        assert!(versions.iter().all(|version| version["version"].is_string()));
        return;
    }
    let coming = &versions[0];
    assert_eq!(coming["version"], Value::Null);
    assert_eq!(coming["date"], Value::Null);
    assert!(coming["id"].as_str().unwrap().starts_with("unreleased-"));
    let coming = entries(coming);
    assert_eq!(coming.len(), fragment_count());
    for entry in coming {
        let reason = entry["reason"].as_str().unwrap_or_default();
        assert!(reason.chars().count() >= 20, "every entry says why: {entry}");
    }
}

#[laravel::test]
async fn mcp_gives_the_same_answer_as_rest(app: Application) {
    let viewer = user().await;
    let rest: Value = app
        .get("/api/changelog")
        .acting_as(&viewer)
        .header("accept", "application/json")
        .await
        .json();
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {
            "name": "core.changelog.list", "arguments": {},
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": MODERN,
                "io.modelcontextprotocol/clientCapabilities": {},
            },
        },
    });
    let response = app
        .post("/mcp")
        .acting_as(&viewer)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", MODERN)
        .header("mcp-method", "tools/call")
        .header("mcp-name", "core.changelog.list")
        .json(request)
        .await;
    assert_eq!(response.status().as_u16(), 200);
    let result: Value = response.json()["result"].clone();
    assert_eq!(result["structuredContent"], rest);
}

#[laravel::test]
async fn unknown_input_is_refused(app: Application) {
    let response = app
        .get("/api/changelog?x=1")
        .acting_as(&user().await)
        .header("accept", "application/json")
        .await;
    assert_eq!(response.status().as_u16(), 422);
}

#[laravel::test]
async fn the_page_shows_the_changelog_and_every_page_names_the_newest_version(app: Application) {
    let viewer = user().await;
    let rest: Value = app
        .get("/api/changelog")
        .acting_as(&viewer)
        .header("accept", "application/json")
        .await
        .json();
    let newest = rest["versions"][0]["id"].clone();
    app.get("/aenderungen")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("changelog/Index")
        .equals("changelog", rest)
        .equals("changelogNewest", newest.clone());
    app.get("/")
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .equals("changelogNewest", newest);
}

#[laravel::test]
async fn guests_get_nothing(app: Application) {
    let response = app.get("/api/changelog").header("accept", "application/json").await;
    assert_eq!(response.status().as_u16(), 401);
    let response = app.get("/aenderungen").await;
    assert!(response.status().is_redirection(), "{}", response.status());
}
