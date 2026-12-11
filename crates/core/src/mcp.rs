//! The Model Context Protocol (MCP) over Streamable HTTP, as pure functions.
//!
//! The application's MCP endpoint (`POST /mcp`) passes the JSON body and the
//! three MCP headers to [`handle`]; it answers directly or asks the
//! application to run one tool ([`Outcome::Call`]), whose result
//! [`call_result`] turns into the JSON-RPC response. No state is kept between
//! requests: the server speaks the stateless revision `2026-07-28`
//! (`server/discover`, version in `_meta`) and, for older clients, the
//! `initialize` handshake of `2025-11-25` without a session
//! (`okf/architecture/registry.md`).

use serde_json::{Map, Value, json};

/// The stateless revision this server prefers.
pub const MODERN_VERSION: &str = "2026-07-28";

/// Revisions answered with per-request `_meta` (the stateless era).
pub const MODERN_VERSIONS: [&str; 1] = [MODERN_VERSION];

/// Revisions answered through the `initialize` handshake, newest first.
pub const LEGACY_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";

const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;
const HEADER_MISMATCH: i64 = -32020;
const UNSUPPORTED_VERSION: i64 = -32022;

/// A tool as `tools/list` shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    /// Unique name, the command's name.
    pub name: String,
    /// What the tool does, for the model.
    pub description: String,
    /// JSON Schema of the arguments (an object schema).
    pub input_schema: Value,
    /// Whether `tools/list` shows it. An unlisted tool (bundle switched
    /// off) can still be called, so the caller gets the same refusal as
    /// over REST instead of "unknown tool".
    pub listed: bool,
}

/// Name and version the server reports about itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerInfo<'a> {
    /// Software name.
    pub name: &'a str,
    /// Software version.
    pub version: &'a str,
    /// Guidance for models on how to use the server.
    pub instructions: &'a str,
}

/// The MCP request headers that must agree with the body.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Headers<'a> {
    /// `MCP-Protocol-Version`.
    pub protocol_version: Option<&'a str>,
    /// `Mcp-Method`.
    pub method: Option<&'a str>,
    /// `Mcp-Name`, possibly in the `=?base64?...?=` form.
    pub name: Option<&'a str>,
}

/// What the endpoint does with one POST.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Send this status and body (`None` = no body, for `202`).
    Reply {
        /// HTTP status.
        status: u16,
        /// JSON-RPC response, if any.
        body: Option<Value>,
    },
    /// Run the tool `name` with `arguments`, then answer with [`call_result`].
    Call {
        /// JSON-RPC id of the request.
        id: Value,
        /// Tool name, already checked against the listed tools.
        name: String,
        /// Arguments object.
        arguments: Map<String, Value>,
    },
}

/// Why a tool run failed, as the REST door would answer it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The HTTP status REST answers with (`403`, `404`, `422`, `500` ...).
    pub status: u16,
    /// A message safe to show to the caller.
    pub message: String,
    /// The field errors of a `422`, as REST answers them under `errors`
    /// (`{"title": ["..."]}`); `None` for every other refusal.
    pub errors: Option<Value>,
}

/// Answers one JSON-RPC message; `tools` are every tool, in any order
/// (listed ones are shown sorted by name).
#[must_use]
pub fn handle(body: &Value, headers: &Headers<'_>, tools: &[Tool], server: &ServerInfo<'_>) -> Outcome {
    let Some(request) = body.as_object() else {
        return error_reply(400, &Value::Null, INVALID_REQUEST, "Invalid Request", None);
    };
    let method = request.get("method").and_then(Value::as_str);
    let (Some("2.0"), Some(method)) = (request.get("jsonrpc").and_then(Value::as_str), method) else {
        return error_reply(400, &Value::Null, INVALID_REQUEST, "Invalid Request", None);
    };
    let Some(id) = request.get("id") else {
        return Outcome::Reply {
            status: 202,
            body: None,
        };
    };
    let empty = Map::new();
    let params = match request.get("params") {
        None => &empty,
        Some(Value::Object(params)) => params,
        Some(_) => return error_reply(400, id, INVALID_PARAMS, "params must be an object", None),
    };
    match version_of(params, headers) {
        Ok(Some(version)) => modern(id, method, params, headers, &version, tools, server),
        Ok(None) => legacy(id, method, params, tools, server),
        Err(outcome) => *outcome,
    }
}

/// The JSON-RPC response for a tool run that [`handle`] asked for.
#[must_use]
pub fn call_result(id: &Value, result: Result<Value, Failure>) -> Value {
    match result {
        Ok(value) => {
            let mut body = json!({
                "content": [{ "type": "text", "text": value.to_string() }],
                "isError": false,
            });
            // MCP: `structuredContent` is an object; other values stay in the text.
            if value.is_object() {
                body["structuredContent"] = value;
            }
            success(id, body)
        }
        Err(failure) if failure.status >= 500 => error_body(id, INTERNAL_ERROR, "Internal error", None),
        Err(failure) => {
            let mut structured = json!({ "status": failure.status, "message": failure.message });
            if let Some(errors) = failure.errors {
                structured["errors"] = errors;
            }
            success(
                id,
                json!({
                    "content": [{ "type": "text", "text": format!("HTTP {}: {}", failure.status, failure.message) }],
                    "structuredContent": structured,
                    "isError": true,
                }),
            )
        }
    }
}

/// `Ok(Some(version))` for a stateless request, `Ok(None)` for the
/// `initialize` era, `Err` for a version or header the server refuses.
fn version_of(params: &Map<String, Value>, headers: &Headers<'_>) -> Result<Option<String>, Box<Outcome>> {
    let meta = params
        .get("_meta")
        .and_then(|meta| meta.get(META_VERSION))
        .and_then(Value::as_str);
    match meta {
        Some(version) if MODERN_VERSIONS.contains(&version) => Ok(Some(version.to_owned())),
        Some(version) => Err(Box::new(unsupported(version))),
        None => match headers.protocol_version {
            None => Ok(None),
            Some(version) if LEGACY_VERSIONS.contains(&version) => Ok(None),
            Some(version) => Err(Box::new(unsupported(version))),
        },
    }
}

fn unsupported(requested: &str) -> Outcome {
    let supported: Vec<&str> = MODERN_VERSIONS.iter().chain(LEGACY_VERSIONS.iter()).copied().collect();
    error_reply(
        400,
        &Value::Null,
        UNSUPPORTED_VERSION,
        "Unsupported protocol version",
        Some(json!({ "supported": supported, "requested": requested })),
    )
}

fn modern(
    id: &Value,
    method: &str,
    params: &Map<String, Value>,
    headers: &Headers<'_>,
    version: &str,
    tools: &[Tool],
    server: &ServerInfo<'_>,
) -> Outcome {
    if let Err(message) = check_headers(method, params, headers, version) {
        return error_reply(400, id, HEADER_MISMATCH, &message, None);
    }
    let result = match method {
        "server/discover" => json!({
            "supportedVersions": MODERN_VERSIONS,
            "capabilities": { "tools": { "listChanged": false } },
            "instructions": server.instructions,
            "ttlMs": 0,
            "cacheScope": "private",
        }),
        "tools/list" => json!({ "tools": list(tools), "ttlMs": 0, "cacheScope": "private" }),
        "tools/call" => return call(id, params, tools),
        _ => return error_reply(404, id, METHOD_NOT_FOUND, "Method not found", None),
    };
    let mut result = result;
    result["_meta"] = json!({ META_SERVER: { "name": server.name, "version": server.version } });
    Outcome::Reply {
        status: 200,
        body: Some(success(id, result)),
    }
}

fn legacy(id: &Value, method: &str, params: &Map<String, Value>, tools: &[Tool], server: &ServerInfo<'_>) -> Outcome {
    let result = match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            let version = requested
                .filter(|version| LEGACY_VERSIONS.contains(version))
                .unwrap_or(LEGACY_VERSIONS[0]);
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": server.name, "version": server.version },
                "instructions": server.instructions,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": list(tools) }),
        "tools/call" => return call(id, params, tools),
        _ => return error_reply(200, id, METHOD_NOT_FOUND, "Method not found", None),
    };
    Outcome::Reply {
        status: 200,
        body: Some(success(id, result)),
    }
}

fn check_headers(
    method: &str,
    params: &Map<String, Value>,
    headers: &Headers<'_>,
    version: &str,
) -> Result<(), String> {
    if headers.protocol_version != Some(version) {
        return Err(format!(
            "Header mismatch: MCP-Protocol-Version {:?} does not match body value {version:?}",
            headers.protocol_version.unwrap_or_default()
        ));
    }
    if headers.method != Some(method) {
        return Err(format!(
            "Header mismatch: Mcp-Method {:?} does not match body value {method:?}",
            headers.method.unwrap_or_default()
        ));
    }
    if method == "tools/call" {
        let body_name = params.get("name").and_then(Value::as_str).unwrap_or_default();
        let header_name = headers.name.map(decode_header);
        if header_name.as_deref() != Some(body_name) {
            return Err(format!(
                "Header mismatch: Mcp-Name {:?} does not match body value {body_name:?}",
                header_name.unwrap_or_default()
            ));
        }
    }
    Ok(())
}

fn call(id: &Value, params: &Map<String, Value>, tools: &[Tool]) -> Outcome {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return error_reply(400, id, INVALID_PARAMS, "params.name must be a string", None);
    };
    if !tools.iter().any(|tool| tool.name == name) {
        return error_reply(400, id, INVALID_PARAMS, &format!("Unknown tool: {name}"), None);
    }
    let arguments = match params.get("arguments") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(arguments)) => arguments.clone(),
        Some(_) => return error_reply(400, id, INVALID_PARAMS, "params.arguments must be an object", None),
    };
    Outcome::Call {
        id: id.clone(),
        name: name.to_owned(),
        arguments,
    }
}

fn list(tools: &[Tool]) -> Vec<Value> {
    let mut sorted: Vec<&Tool> = tools.iter().filter(|tool| tool.listed).collect();
    sorted.sort_by(|left, right| left.name.cmp(&right.name));
    sorted
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": tool.input_schema,
            })
        })
        .collect()
}

fn success(id: &Value, mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error_body(id: &Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut error = json!({ "code": code, "message": message });
    if let Some(data) = data {
        error["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

fn error_reply(status: u16, id: &Value, code: i64, message: &str, data: Option<Value>) -> Outcome {
    Outcome::Reply {
        status,
        body: Some(error_body(id, code, message, data)),
    }
}

/// Decodes the `=?base64?...?=` sentinel form of a header value; any other
/// value is returned as it is. An invalid encoding decodes to an empty
/// string, which matches no tool name.
#[must_use]
pub fn decode_header(value: &str) -> String {
    match value.strip_prefix("=?base64?").and_then(|rest| rest.strip_suffix("?=")) {
        Some(encoded) => base64_decode(encoded)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or_default(),
        None => value.to_owned(),
    }
}

fn base64_decode(encoded: &str) -> Option<Vec<u8>> {
    let mut bits: u32 = 0;
    let mut count = 0;
    let mut bytes = Vec::with_capacity(encoded.len() * 3 / 4);
    for byte in encoded.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push(u8::try_from((bits >> count) & 0xFF).ok()?);
        }
    }
    Some(bytes)
}

#[cfg(test)]
#[path = "mcp_tests.rs"]
mod tests;
