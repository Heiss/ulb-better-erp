//! `core.changelog.list`: the changelog over REST and MCP (CHG-04).

use serde::Deserialize;
use serde_json::json;
use ulb_core::registry::CORE;

use crate::registry::{Call, Command, CommandFuture, Method, ShowsNoPersons};

inventory::submit! {
    Command {
        bundle: CORE,
        name: "core.changelog.list",
        method: Method::Get,
        path: "/api/changelog",
        status: 200,
        description: "Lists what changed in each version of the platform and why, newest first: \
            `current` is the running version (null outside a release); each version has `groups` \
            (kind `neu`, `geändert` or `behoben`) with entries of `text` (what changed) and `reason` \
            (why). A version without `version` is the coming one, not yet released.",
        input_schema: || json!({
            "type": "object",
            "properties": {},
            "additionalProperties": false,
        }),
        run: list,
    }
}

inventory::submit! {
    ShowsNoPersons {
        command: "core.changelog.list",
        reason: "release notes of the build, no persons",
    }
}

/// No input; anything else is `422`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {}

fn list(call: Call) -> CommandFuture {
    Box::pin(async move {
        let Input {} = call.input()?;
        Ok(json!(super::current()))
    })
}
