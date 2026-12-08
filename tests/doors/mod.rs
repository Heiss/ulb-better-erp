//! The two doors of a command (#13): REST and MCP. Shared by the tests that
//! prove both answer alike (`tests/registry.rs`, `tests/org.rs`).
#![allow(dead_code)]

use app::models::User;
use app::registry::{Command, Method};
use laravel::http::Method as HttpMethod;
use laravel::testing::prelude::*;
use serde_json::Value;

pub const MODERN: &str = "2026-07-28";

fn http_method(method: Method) -> HttpMethod {
    match method {
        Method::Get => HttpMethod::GET,
        Method::Post => HttpMethod::POST,
        Method::Put => HttpMethod::PUT,
        Method::Patch => HttpMethod::PATCH,
        Method::Delete => HttpMethod::DELETE,
    }
}

/// Calls `command` through REST: path parameters from `input`, the rest in
/// the query (GET, DELETE) or the body.
pub async fn rest(app: &Application, user: &User, command: &Command, input: &Value) -> (u16, Value) {
    let mut rest = input.as_object().cloned().unwrap_or_default();
    let path =
        ulb_core::registry::path_params(command.path)
            .into_iter()
            .fold(command.path.to_owned(), |path, param| {
                let value = rest.remove(param).map(|value| value.to_string()).unwrap_or_default();
                path.replace(&format!("{{{param}}}"), value.trim_matches('"'))
            });
    let request = if command.method.reads_query() {
        let query: Vec<String> = rest
            .iter()
            .map(|(name, value)| format!("{name}={}", value.to_string().trim_matches('"')))
            .collect();
        app.request(http_method(command.method), format!("{path}?{}", query.join("&")))
            .acting_as(user)
            .header("accept", "application/json")
    } else {
        app.request(http_method(command.method), path)
            .acting_as(user)
            .json(Value::Object(rest))
    };
    let response = request.await;
    let body = if response.text().is_empty() {
        Value::Null
    } else {
        response.json()
    };
    (response.status().as_u16(), body)
}

pub fn mcp_request(id: u64, method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

pub async fn mcp(app: &Application, user: &User, method: &str, name: Option<&str>, params: Value) -> (u16, Value) {
    let mut request = app
        .post("/mcp")
        .acting_as(user)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", MODERN)
        .header("mcp-method", method);
    if let Some(name) = name {
        request = request.header("mcp-name", name);
    }
    let response = request.json(mcp_request(1, method, params)).await;
    (response.status().as_u16(), response.json())
}

/// Calls `command` as an MCP tool; returns the status REST would answer and
/// the result value (the structured content of a success).
pub async fn tool(app: &Application, user: &User, command: &Command, input: &Value) -> (u16, Value) {
    let params = json!({ "name": command.name, "arguments": input });
    let (http, body) = mcp(app, user, "tools/call", Some(command.name), params).await;
    assert_eq!(http, 200, "{body}");
    let result = &body["result"];
    if body.get("error").is_some() {
        return (500, body["error"].clone());
    }
    if result["isError"] == true {
        let status = result["structuredContent"]["status"].as_u64().unwrap_or_default();
        return (
            u16::try_from(status).unwrap_or_default(),
            result["structuredContent"].clone(),
        );
    }
    // `structuredContent` must be an object (MCP); the text block carries
    // the command's value exactly as REST answers it.
    let structured = &result["structuredContent"];
    assert!(
        structured.is_null() || structured.is_object(),
        "{}: structuredContent must be an object or absent: {body}",
        command.name
    );
    let text = result["content"][0]["text"].as_str().unwrap_or("null");
    (command.status, serde_json::from_str(text).unwrap_or(Value::Null))
}
