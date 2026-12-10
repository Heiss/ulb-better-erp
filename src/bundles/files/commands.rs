//! The commands of the bundle `files`: one implementation each for REST and
//! MCP (`okf/architecture/registry.md`). The bytes travel as standard
//! base64 in `content`, so both doors carry them alike.

use serde::Deserialize;
use serde_json::{Value, json};
use ulb_bundle_files::{self as rules, MAX_API_BYTES, MAX_NAME_BYTES, Origin, Sort};

use super::{KEY, download, list, rejected, upload};
use crate::registry::{Call, Command, CommandFuture, CommandSpace, Method, SpaceOf, to_json};

fn id_property() -> Value {
    json!({ "type": "integer", "minimum": 1 })
}

fn sort_property() -> Value {
    let keys: Vec<&str> = Sort::ALL.iter().map(|sort| sort.key()).collect();
    json!({ "type": "string", "enum": keys, "description": "Order of the list, default name" })
}

fn index_schema() -> Value {
    json!({
        "type": "object",
        "properties": { "space_id": id_property(), "sort": sort_property() },
        "required": ["space_id"],
        "additionalProperties": false,
    })
}

fn store_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "space_id": id_property(),
            "name": { "type": "string", "minLength": 1, "maxLength": MAX_NAME_BYTES },
            "content": {
                "type": "string",
                "contentEncoding": "base64",
                "description": format!(
                    "The file's bytes as standard base64, at most {MAX_API_BYTES} bytes decoded; larger files \
                     (up to 10 MiB) go through the page"
                ),
            },
        },
        "required": ["space_id", "name", "content"],
        "additionalProperties": false,
    })
}

fn show_schema() -> Value {
    json!({
        "type": "object",
        "properties": { "space_id": id_property(), "file_id": id_property() },
        "required": ["space_id", "file_id"],
        "additionalProperties": false,
    })
}

inventory::submit! {
    Command {
        bundle: KEY, name: "files.index", method: Method::Get, path: "/api/spaces/{space_id}/files", status: 200,
        description: "Lists the files of a space with origin (upload, work-item, wiki, chat, ticket), size, type, \
            uploader and time; sort by name (default), newest or largest. 404 if the caller may not see the space.",
        input_schema: index_schema, run: index,
    }
}
inventory::submit! { CommandSpace { command: "files.index", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "files.store", method: Method::Post, path: "/api/spaces/{space_id}/files", status: 201,
        description: "Uploads a file into a space: name and content as base64 (at most 1 MiB here, 10 MiB on the \
            page). Needs files.upload on the space's team.",
        input_schema: store_schema, run: store,
    }
}
inventory::submit! { CommandSpace { command: "files.store", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "files.show", method: Method::Get, path: "/api/spaces/{space_id}/files/{file_id}",
        status: 200,
        description: "Downloads a file of a space: its details and its content as base64. 404 if the caller may not \
            see the space or the file lies in another space.",
        input_schema: show_schema, run: show,
    }
}
inventory::submit! { CommandSpace { command: "files.show", space: SpaceOf::Path } }

#[derive(Debug, Deserialize)]
struct IndexInput {
    sort: Option<String>,
}

fn index(call: Call) -> CommandFuture {
    Box::pin(async move {
        let space_id = call.id("space_id")?;
        let input: IndexInput = call.input()?;
        to_json(list(call.user.id, space_id, Sort::parse(input.sort.as_deref())).await?)
    })
}

#[derive(Debug, Deserialize)]
struct StoreInput {
    name: String,
    content: String,
}

fn store(call: Call) -> CommandFuture {
    Box::pin(async move {
        let space_id = call.id("space_id")?;
        let input: StoreInput = call.input()?;
        // The space and the right come first: a hidden space answers 404
        // before anything about the content is told.
        super::require_upload(
            call.user.id,
            &crate::spaces::require_visible(call.user.id, space_id).await?,
        )
        .await?;
        let bytes = rules::decode(&input.content).map_err(|error| rejected(&error))?;
        to_json(upload(call.user.id, space_id, &input.name, bytes, Origin::Upload).await?)
    })
}

fn show(call: Call) -> CommandFuture {
    Box::pin(async move {
        let (view, bytes) = download(call.user.id, call.id("space_id")?, call.id("file_id")?).await?;
        let mut value = to_json(view)?;
        value["content"] = json!(rules::encode(&bytes));
        Ok(value)
    })
}
