//! Commands of the event log: one implementation each, reached through
//! REST and MCP alike (`registry`). Reading only: events are appended by
//! the bundles' own code, never by a caller.

use serde::Deserialize;
use serde_json::{Value, json};
use ulb_core::registry::CORE;

use super::history;
use crate::references::not_found;
use crate::registry::{Call, Command, CommandFuture, Method};

inventory::submit! {
    Command {
        bundle: CORE,
        name: "events.history",
        method: Method::Get,
        path: "/api/events/{reference}",
        status: 200,
        description: "Shows the history of one artifact, newest first: who (an account only to viewers who may see that person, else `hidden`, RCH-02), what, when (in its source and \
            when recorded), the state before and after, and the fields that changed. At most 50 events; \
            pass `next` as `before` for the next page. 404 when the artifact does not exist or is not visible.",
        input_schema: || json!({
            "type": "object",
            "properties": {
                "reference": { "type": "string", "description": "Artifact ID, e.g. `WI-405`" },
                "before": { "type": "integer", "minimum": 1, "description": "Only events older than this event ID" },
            },
            "required": ["reference"],
            "additionalProperties": false,
        }),
        run: show,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    reference: Value,
    #[serde(default)]
    before: Option<Value>,
}

/// A REST query passes numbers as text, MCP as numbers; both mean the same.
fn cursor(value: Option<&Value>) -> laravel::Result<Option<u64>> {
    let Some(value) = value else { return Ok(None) };
    let parsed = match value {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.parse().ok(),
        _ => None,
    };
    match parsed {
        Some(before) if before > 0 => Ok(Some(before)),
        _ => Err(laravel::abort_with(422, "`before` must be a positive event ID")),
    }
}

fn show(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: Input = call.input()?;
        let before = cursor(input.before.as_ref())?;
        let reference = input.reference.as_str().unwrap_or_default();
        let history = history(call.user.id, reference, before).await?.ok_or_else(not_found)?;
        Ok(json!(history))
    })
}
