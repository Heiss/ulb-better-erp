use serde_json::{Value, json};

use super::*;

const SERVER: ServerInfo<'static> = ServerInfo {
    name: "ulb-better-erp",
    version: "0.1.0",
    instructions: "Use the tools.",
};

fn tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "zeta.run".into(),
            description: "Z".into(),
            input_schema: json!({ "type": "object" }),
            listed: true,
        },
        Tool {
            name: "hidden.run".into(),
            description: "H".into(),
            input_schema: json!({ "type": "object" }),
            listed: false,
        },
        Tool {
            name: "alpha.run".into(),
            description: "A".into(),
            input_schema: json!({ "type": "object", "additionalProperties": false }),
            listed: true,
        },
    ]
}

fn modern_request(id: u64, method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": MODERN_VERSION,
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

fn headers<'a>(method: &'a str, name: Option<&'a str>) -> Headers<'a> {
    Headers {
        protocol_version: Some(MODERN_VERSION),
        method: Some(method),
        name,
    }
}

fn reply(outcome: Outcome) -> (u16, Value) {
    match outcome {
        Outcome::Reply { status, body } => (status, body.unwrap_or(Value::Null)),
        Outcome::Call { .. } => panic!("expected a reply, got {outcome:?}"),
    }
}

#[test]
fn discover_lists_versions_capabilities_and_identity() {
    let body = modern_request(1, "server/discover", json!({}));
    let (status, response) = reply(handle(&body, &headers("server/discover", None), &tools(), &SERVER));
    assert_eq!(status, 200);
    assert_eq!(response["id"], 1);
    let result = &response["result"];
    assert_eq!(result["resultType"], "complete");
    assert_eq!(result["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(result["capabilities"]["tools"]["listChanged"], false);
    assert_eq!(result["instructions"], "Use the tools.");
    assert_eq!(result["cacheScope"], "private");
    assert_eq!(result["ttlMs"], 0);
    assert_eq!(
        result["_meta"]["io.modelcontextprotocol/serverInfo"],
        json!({ "name": "ulb-better-erp", "version": "0.1.0" })
    );
}

#[test]
fn tools_are_listed_sorted_by_name() {
    let body = modern_request(2, "tools/list", json!({}));
    let (status, response) = reply(handle(&body, &headers("tools/list", None), &tools(), &SERVER));
    assert_eq!(status, 200);
    let names: Vec<&str> = response["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert_eq!(names, ["alpha.run", "zeta.run"]);
    assert_eq!(
        response["result"]["tools"][0]["inputSchema"],
        json!({ "type": "object", "additionalProperties": false })
    );
    assert_eq!(response["result"]["tools"][0]["description"], "A");
    assert_eq!(response["result"]["resultType"], "complete");
}

#[test]
fn a_known_tool_is_handed_to_the_application() {
    let body = modern_request(3, "tools/call", json!({ "name": "alpha.run", "arguments": { "x": 1 } }));
    let outcome = handle(&body, &headers("tools/call", Some("alpha.run")), &tools(), &SERVER);
    let Outcome::Call { id, name, arguments } = outcome else {
        panic!("expected a call, got {outcome:?}");
    };
    assert_eq!(id, json!(3));
    assert_eq!(name, "alpha.run");
    assert_eq!(Value::Object(arguments), json!({ "x": 1 }));
}

#[test]
fn missing_arguments_are_an_empty_object() {
    let body = modern_request(3, "tools/call", json!({ "name": "alpha.run", "arguments": null }));
    let outcome = handle(&body, &headers("tools/call", Some("alpha.run")), &tools(), &SERVER);
    assert!(matches!(outcome, Outcome::Call { arguments, .. } if arguments.is_empty()));
}

#[test]
fn arguments_that_are_not_an_object_are_refused() {
    let body = modern_request(3, "tools/call", json!({ "name": "alpha.run", "arguments": [1] }));
    let (status, response) = reply(handle(
        &body,
        &headers("tools/call", Some("alpha.run")),
        &tools(),
        &SERVER,
    ));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["code"], -32602);
}

#[test]
fn an_unknown_tool_is_an_invalid_params_error() {
    let body = modern_request(4, "tools/call", json!({ "name": "missing.run" }));
    let (status, response) = reply(handle(
        &body,
        &headers("tools/call", Some("missing.run")),
        &tools(),
        &SERVER,
    ));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["code"], -32602);
    assert_eq!(response["error"]["message"], "Unknown tool: missing.run");
    assert_eq!(response["id"], 4);
}

#[test]
fn a_call_without_a_name_is_refused() {
    let body = modern_request(4, "tools/call", json!({}));
    let (status, response) = reply(handle(&body, &headers("tools/call", Some("")), &tools(), &SERVER));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["code"], -32602);
}

#[test]
fn an_unknown_method_is_404_method_not_found() {
    let body = modern_request(5, "prompts/list", json!({}));
    let (status, response) = reply(handle(&body, &headers("prompts/list", None), &tools(), &SERVER));
    assert_eq!(status, 404);
    assert_eq!(response["error"]["code"], -32601);
}

#[test]
fn an_unsupported_version_lists_the_supported_ones() {
    let mut body = modern_request(6, "tools/list", json!({}));
    body["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] = json!("1900-01-01");
    let (status, response) = reply(handle(&body, &headers("tools/list", None), &tools(), &SERVER));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["code"], -32022);
    assert_eq!(
        response["error"]["data"],
        json!({ "supported": ["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26"], "requested": "1900-01-01" })
    );
}

#[test]
fn an_unsupported_version_header_without_meta_is_refused() {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let headers = Headers {
        protocol_version: Some("2024-11-05"),
        ..Headers::default()
    };
    let (status, response) = reply(handle(&body, &headers, &tools(), &SERVER));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["data"]["requested"], "2024-11-05");
}

#[test]
fn a_version_header_that_differs_from_the_body_is_a_header_mismatch() {
    let body = modern_request(7, "tools/list", json!({}));
    let headers = Headers {
        protocol_version: Some("2025-11-25"),
        method: Some("tools/list"),
        name: None,
    };
    let (status, response) = reply(handle(&body, &headers, &tools(), &SERVER));
    assert_eq!(status, 400);
    assert_eq!(response["error"]["code"], -32020);
    assert_eq!(response["id"], 7);
}

#[test]
fn a_missing_version_header_is_a_header_mismatch() {
    let body = modern_request(7, "tools/list", json!({}));
    let headers = Headers {
        protocol_version: None,
        method: Some("tools/list"),
        name: None,
    };
    let (status, response) = reply(handle(&body, &headers, &tools(), &SERVER));
    assert_eq!((status, response["error"]["code"].clone()), (400, json!(-32020)));
}

#[test]
fn a_method_header_that_differs_from_the_body_is_a_header_mismatch() {
    let body = modern_request(8, "tools/list", json!({}));
    let (status, response) = reply(handle(&body, &headers("server/discover", None), &tools(), &SERVER));
    assert_eq!((status, response["error"]["code"].clone()), (400, json!(-32020)));
}

#[test]
fn a_name_header_that_differs_from_the_body_is_a_header_mismatch() {
    let body = modern_request(9, "tools/call", json!({ "name": "alpha.run" }));
    let (status, response) = reply(handle(
        &body,
        &headers("tools/call", Some("zeta.run")),
        &tools(),
        &SERVER,
    ));
    assert_eq!((status, response["error"]["code"].clone()), (400, json!(-32020)));
    let (status, _) = reply(handle(&body, &headers("tools/call", None), &tools(), &SERVER));
    assert_eq!(status, 400);
}

#[test]
fn a_base64_name_header_is_decoded_before_the_comparison() {
    // "alpha.run" in Base64.
    let body = modern_request(9, "tools/call", json!({ "name": "alpha.run" }));
    let outcome = handle(
        &body,
        &headers("tools/call", Some("=?base64?YWxwaGEucnVu?=")),
        &tools(),
        &SERVER,
    );
    assert!(matches!(outcome, Outcome::Call { .. }));
}

#[test]
fn header_values_decode() {
    assert_eq!(decode_header("plain"), "plain");
    assert_eq!(decode_header("=?base64?SGVsbG8sIOS4lueVjA==?="), "Hello, 世界");
    assert_eq!(decode_header("=?base64?IHBhZGRlZCA=?="), " padded ");
    assert_eq!(decode_header("=?base64?bGluZTEKbGluZTI=?="), "line1\nline2");
    assert_eq!(decode_header("=?base64?Pz8/Pz4+?="), "????>>");
    assert_eq!(decode_header("=?base64?no*valid?="), "");
    assert_eq!(decode_header("=?base64?/w==?="), "", "not UTF-8");
}

#[test]
fn a_notification_is_accepted_without_a_body() {
    let body = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert_eq!(
        handle(&body, &Headers::default(), &tools(), &SERVER),
        Outcome::Reply {
            status: 202,
            body: None
        }
    );
}

#[test]
fn a_body_that_is_not_json_rpc_is_an_invalid_request() {
    for body in [
        json!([1]),
        json!({ "jsonrpc": "1.0", "id": 1, "method": "tools/list" }),
        json!({ "jsonrpc": "2.0", "id": 1 }),
    ] {
        let (status, response) = reply(handle(&body, &Headers::default(), &tools(), &SERVER));
        assert_eq!(status, 400, "{body}");
        assert_eq!(response["error"]["code"], -32600);
        assert_eq!(response["id"], Value::Null);
    }
}

#[test]
fn params_that_are_not_an_object_are_refused() {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": [] });
    let (status, response) = reply(handle(&body, &Headers::default(), &tools(), &SERVER));
    assert_eq!((status, response["error"]["code"].clone()), (400, json!(-32602)));
}

#[test]
fn legacy_initialize_answers_without_a_session() {
    let body = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "c", "version": "1" } },
    });
    let (status, response) = reply(handle(&body, &Headers::default(), &tools(), &SERVER));
    assert_eq!(status, 200);
    let result = &response["result"];
    assert_eq!(result["protocolVersion"], "2025-06-18");
    assert_eq!(result["serverInfo"]["name"], "ulb-better-erp");
    assert_eq!(result["capabilities"]["tools"]["listChanged"], false);
    assert_eq!(result["instructions"], "Use the tools.");
}

#[test]
fn legacy_initialize_offers_the_newest_legacy_version_for_an_unknown_one() {
    let body =
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2099-01-01" } });
    let (_, response) = reply(handle(&body, &Headers::default(), &tools(), &SERVER));
    assert_eq!(response["result"]["protocolVersion"], "2025-11-25");
}

#[test]
fn legacy_ping_tools_and_calls_work_with_a_legacy_header() {
    let headers = Headers {
        protocol_version: Some("2025-11-25"),
        ..Headers::default()
    };
    let ping = json!({ "jsonrpc": "2.0", "id": "p", "method": "ping" });
    let (status, response) = reply(handle(&ping, &headers, &tools(), &SERVER));
    assert_eq!(
        (status, response["result"]["resultType"].clone()),
        (200, json!("complete"))
    );

    let list = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
    let (_, response) = reply(handle(&list, &headers, &tools(), &SERVER));
    assert_eq!(response["result"]["tools"][1]["name"], "zeta.run");
    assert_eq!(response["result"].get("ttlMs"), None);

    let call = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "zeta.run" } });
    let outcome = handle(&call, &headers, &tools(), &SERVER);
    assert!(matches!(outcome, Outcome::Call { .. }));
}

#[test]
fn legacy_unknown_methods_answer_200_with_method_not_found() {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover" });
    let (status, response) = reply(handle(&body, &Headers::default(), &tools(), &SERVER));
    assert_eq!((status, response["error"]["code"].clone()), (200, json!(-32601)));
}

#[test]
fn a_successful_run_carries_text_and_structured_content() {
    let response = call_result(&json!(1), Ok(json!({ "a": [1, 2] })));
    let result = &response["result"];
    assert_eq!(result["isError"], false);
    assert_eq!(result["resultType"], "complete");
    assert_eq!(result["structuredContent"], json!({ "a": [1, 2] }));
    assert_eq!(result["content"][0], json!({ "type": "text", "text": "{\"a\":[1,2]}" }));
}

/// MCP requires `structuredContent` to be an object: a list or nothing
/// stays in the text block only.
#[test]
fn structured_content_is_only_for_objects() {
    let response = call_result(&json!(1), Ok(Value::Null));
    assert_eq!(response["result"].get("structuredContent"), None);
    let response = call_result(&json!(1), Ok(json!([1])));
    assert_eq!(response["result"].get("structuredContent"), None);
    let response = call_result(&json!(1), Ok(json!({ "a": 1 })));
    assert_eq!(response["result"]["structuredContent"], json!({ "a": 1 }));
}

#[test]
fn a_refusal_is_a_tool_error_with_the_rest_status() {
    let failure = Failure {
        status: 403,
        message: "forbidden".into(),
        errors: None,
    };
    let response = call_result(&json!(2), Err(failure));
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(
        result["structuredContent"],
        json!({ "status": 403, "message": "forbidden" })
    );
    assert_eq!(result["content"][0]["text"], "HTTP 403: forbidden");
    assert_eq!(response["id"], 2);
}

/// Field errors reach MCP as REST shows them, so a client learns which
/// field to correct (finding of #17: MCP dropped them).
#[test]
fn a_refusal_of_fields_carries_the_field_errors() {
    let failure = Failure {
        status: 422,
        message: "The title field is required.".into(),
        errors: Some(json!({ "title": ["The title field is required."] })),
    };
    let response = call_result(&json!(4), Err(failure));
    assert_eq!(
        response["result"]["structuredContent"],
        json!({
            "status": 422,
            "message": "The title field is required.",
            "errors": { "title": ["The title field is required."] },
        })
    );
}

#[test]
fn a_server_error_is_an_internal_error_without_details() {
    for status in [500, 503] {
        let failure = Failure {
            status,
            message: "secret detail".into(),
            errors: None,
        };
        let response = call_result(&json!(3), Err(failure));
        assert_eq!(response["error"]["code"], -32603);
        assert!(!response.to_string().contains("secret"));
    }
    let failure = Failure {
        status: 499,
        message: "client".into(),
        errors: None,
    };
    assert_eq!(call_result(&json!(3), Err(failure))["result"]["isError"], true);
}

#[test]
fn an_unlisted_tool_is_hidden_but_callable() {
    let body = modern_request(2, "tools/list", json!({}));
    let (_, response) = reply(handle(&body, &headers("tools/list", None), &tools(), &SERVER));
    assert!(!response.to_string().contains("hidden.run"));
    let body = modern_request(3, "tools/call", json!({ "name": "hidden.run" }));
    let outcome = handle(&body, &headers("tools/call", Some("hidden.run")), &tools(), &SERVER);
    assert!(matches!(outcome, Outcome::Call { name, .. } if name == "hidden.run"));
}
