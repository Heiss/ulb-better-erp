//! Text blocks of a space's team (#50, TKT-05): prepared answers with
//! placeholders, kept per space by who manages it, read and filled in by
//! everyone who sees the space. The rules (placeholders, limits) are in
//! `ulb_bundle_tickets::text_blocks`. Page `/ticket-text-blocks/{space_id}`.

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use ulb_bundle_tickets::rules::{self, MAX_BODY_CHARS};
use ulb_bundle_tickets::text_blocks::{self, MAX_PER_SPACE, MAX_TITLE_CHARS, TextBlockError, Values};

use super::commands::ticket_space;
use super::handling::team_ticket;
use super::{KEY, Ticket, TicketDesk, TicketTextBlock};
use crate::models::User;
use crate::registry::{Call, Command, CommandFuture, CommandSpace, Method, SpaceOf, Views};
use crate::spaces::{SPACES_MANAGE, Space, require_visible};

fn invalid(error: &TextBlockError) -> laravel::Error {
    laravel::abort_with(422, error.to_string())
}

fn id_property() -> Value {
    json!({ "type": "integer", "minimum": 1 })
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

fn texts() -> Value {
    json!({
        "title": { "type": "string", "minLength": 1, "maxLength": MAX_TITLE_CHARS },
        "body": {
            "type": "string", "minLength": 1, "maxLength": MAX_BODY_CHARS,
            "description": "Template; placeholders {{ticket}}, {{subject}}, {{requester}}, {{desk}}",
        },
    })
}

fn list_schema() -> Value {
    object(json!({ "space_id": id_property() }), &["space_id"])
}

fn store_schema() -> Value {
    let mut properties = texts();
    properties["space_id"] = id_property();
    object(properties, &["space_id", "title", "body"])
}

fn update_schema() -> Value {
    let mut properties = texts();
    properties["space_id"] = id_property();
    properties["text_block_id"] = id_property();
    object(properties, &["space_id", "text_block_id", "title", "body"])
}

fn destroy_schema() -> Value {
    object(
        json!({ "space_id": id_property(), "text_block_id": id_property() }),
        &["space_id", "text_block_id"],
    )
}

fn render_schema() -> Value {
    object(
        json!({ "ticket_id": id_property(), "text_block_id": id_property() }),
        &["ticket_id", "text_block_id"],
    )
}

inventory::submit! {
    Command {
        bundle: KEY, name: "tickets.text_blocks.list", method: Method::Get,
        path: "/api/spaces/{space_id}/ticket-text-blocks", status: 200,
        description: "The space's text blocks, sorted by title, and the placeholders they may use. For everyone \
            who sees the space; 404 for everyone else.",
        input_schema: list_schema, run: list,
    }
}
inventory::submit! { CommandSpace { command: "tickets.text_blocks.list", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "tickets.text_blocks.store", method: Method::Post,
        path: "/api/spaces/{space_id}/ticket-text-blocks", status: 201,
        description: "Adds a text block to the space (at most 200). Unknown placeholders are refused (422). Needs \
            `spaces.manage` for the space's team (403); 404 if the caller may not see the space.",
        input_schema: store_schema, run: store,
    }
}
inventory::submit! { CommandSpace { command: "tickets.text_blocks.store", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "tickets.text_blocks.update", method: Method::Put,
        path: "/api/spaces/{space_id}/ticket-text-blocks/{text_block_id}", status: 200,
        description: "Changes a text block's title and text. Needs `spaces.manage` for the space's team (403); \
            404 for a text block of another space.",
        input_schema: update_schema, run: update_block,
    }
}
inventory::submit! { CommandSpace { command: "tickets.text_blocks.update", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "tickets.text_blocks.destroy", method: Method::Delete,
        path: "/api/spaces/{space_id}/ticket-text-blocks/{text_block_id}", status: 200,
        description: "Removes a text block. Needs `spaces.manage` for the space's team (403); 404 for a text \
            block of another space.",
        input_schema: destroy_schema, run: destroy,
    }
}
inventory::submit! { CommandSpace { command: "tickets.text_blocks.destroy", space: SpaceOf::Path } }

inventory::submit! {
    Command {
        bundle: KEY, name: "tickets.text_blocks.render", method: Method::Get,
        path: "/api/tickets/{ticket_id}/text-blocks/{text_block_id}", status: 200,
        description: "A text block of the ticket's space filled in for the ticket, ready to send as an answer or \
            note. Only the service team (403 for the requester); 404 for a text block of another space.",
        input_schema: render_schema, run: render,
    }
}
inventory::submit! { CommandSpace { command: "tickets.text_blocks.render", space: SpaceOf::Object(ticket_space) } }

inventory::submit! {
    Views {
        bundle: KEY,
        prefix: "/ticket-text-blocks",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/{space_id}", page);
            });
        },
        params: &[],
    }
}

#[derive(Deserialize)]
struct ListInput {
    space_id: u64,
}

#[derive(Deserialize)]
struct StoreInput {
    space_id: u64,
    title: Option<String>,
    body: Option<String>,
}

#[derive(Deserialize)]
struct UpdateInput {
    space_id: u64,
    text_block_id: u64,
    title: Option<String>,
    body: Option<String>,
}

#[derive(Deserialize)]
struct BlockRef {
    space_id: u64,
    text_block_id: u64,
}

#[derive(Deserialize)]
struct RenderInput {
    ticket_id: u64,
    text_block_id: u64,
}

fn view(block: &TicketTextBlock) -> Value {
    json!({ "id": block.id, "space_id": block.space_id, "title": block.title, "body": block.body })
}

/// Whether `user_id` manages `space` (`spaces.manage` for its team).
async fn manages(user_id: u64, space: &Space) -> laravel::Result<bool> {
    let tree = crate::org::load_tree().await?;
    Ok(crate::roles::actor(user_id)
        .await?
        .require(&tree, SPACES_MANAGE, space.team_id)
        .is_ok())
}

/// The space `space_id` for who manages it: `404` for who may not see it,
/// `403` for who sees but does not manage it.
async fn managed_space(user_id: u64, space_id: u64) -> laravel::Result<Space> {
    let space = require_visible(user_id, space_id).await?;
    let tree = crate::org::load_tree().await?;
    crate::roles::actor(user_id)
        .await?
        .require(&tree, SPACES_MANAGE, space.team_id)
        .map_err(|error| crate::roles::refused(&error))?;
    Ok(space)
}

/// The text block `id` of `space_id`, `404` for one of another space.
async fn block_of(space_id: u64, id: u64) -> laravel::Result<TicketTextBlock> {
    TicketTextBlock::query()
        .filter(TicketTextBlock::id.eq(id) & TicketTextBlock::space_id.eq(space_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "no text block"))
}

/// The space's text blocks, sorted by title.
async fn blocks(space_id: u64) -> laravel::Result<Vec<TicketTextBlock>> {
    let mut blocks = TicketTextBlock::query()
        .filter(TicketTextBlock::space_id.eq(space_id))
        .get()
        .await?;
    blocks.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then(a.id.cmp(&b.id))
    });
    Ok(blocks)
}

/// Titles of the space's text blocks, for the ticket page of the team.
pub(super) async fn titles(space_id: u64) -> laravel::Result<Vec<Value>> {
    Ok(blocks(space_id)
        .await?
        .iter()
        .map(|block| json!({ "id": block.id, "title": block.title }))
        .collect())
}

fn checked(title: Option<&str>, body: Option<&str>) -> laravel::Result<(String, String)> {
    let title = text_blocks::check_title(title.unwrap_or_default()).map_err(|error| invalid(&error))?;
    let body = text_blocks::check_template(body.unwrap_or_default()).map_err(|error| invalid(&error))?;
    Ok((title, body))
}

fn list(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: ListInput = call.input()?;
        let space = require_visible(call.user.id, input.space_id).await?;
        let blocks: Vec<Value> = blocks(space.id).await?.iter().map(view).collect();
        Ok(json!({ "text_blocks": blocks, "placeholders": text_blocks::placeholders() }))
    })
}

fn store(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: StoreInput = call.input()?;
        let space = managed_space(call.user.id, input.space_id).await?;
        let (title, body) = checked(input.title.as_deref(), input.body.as_deref())?;
        let count = TicketTextBlock::query()
            .filter(TicketTextBlock::space_id.eq(space.id))
            .count()
            .await?;
        if usize::try_from(count).unwrap_or(usize::MAX) >= MAX_PER_SPACE {
            return Err(laravel::abort_with(
                422,
                format!("Ein Raum hat höchstens {MAX_PER_SPACE} Textbausteine."),
            ));
        }
        let block = create!(TicketTextBlock {
            space_id: space.id,
            title: title,
            body: body
        })
        .await?;
        Ok(view(&block))
    })
}

fn update_block(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: UpdateInput = call.input()?;
        let space = managed_space(call.user.id, input.space_id).await?;
        let mut block = block_of(space.id, input.text_block_id).await?;
        let (title, body) = checked(input.title.as_deref(), input.body.as_deref())?;
        update!(block {
            title: title,
            body: body
        })
        .await?;
        Ok(view(&block))
    })
}

fn destroy(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: BlockRef = call.input()?;
        let space = managed_space(call.user.id, input.space_id).await?;
        block_of(space.id, input.text_block_id).await?.delete().await?;
        Ok(json!({ "deleted": input.text_block_id }))
    })
}

/// The placeholders' values for `ticket`.
async fn values(ticket: &Ticket) -> laravel::Result<Values> {
    let requester = match ticket.requester_id {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };
    let desk = TicketDesk::query()
        .filter(TicketDesk::space_id.eq(ticket.space_id))
        .first()
        .await?;
    Ok(Values {
        ticket: rules::ticket_id(ticket.id),
        subject: ticket.subject.clone(),
        requester: requester.or_else(|| ticket.requester_email.clone()).unwrap_or_default(),
        desk: desk.map(|desk| desk.name).unwrap_or_default(),
    })
}

fn render(call: Call) -> CommandFuture {
    Box::pin(async move {
        let input: RenderInput = call.input()?;
        let ticket = team_ticket(call.user.id, input.ticket_id).await?;
        let block = block_of(ticket.space_id, input.text_block_id).await?;
        let text = text_blocks::render(&block.body, &values(&ticket).await?);
        Ok(json!({ "id": block.id, "title": block.title, "text": text }))
    })
}

/// `GET /ticket-text-blocks/{space_id}`: the space's text blocks, editable
/// by who manages the space; `404` for who may not see it.
async fn page(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Page> {
    let space_id = params.get("space_id").and_then(|raw| raw.parse().ok()).or_abort(404)?;
    let space = require_visible(user.id, space_id).await?;
    let blocks: Vec<Value> = blocks(space.id).await?.iter().map(view).collect();
    Ok(inertia::render(
        "tickets/TextBlocks",
        props! {
            space => json!({ "id": space.id, "name": space.name }),
            manages => manages(user.id, &space).await?,
            text_blocks => blocks,
            placeholders => text_blocks::placeholders(),
            limits => json!({ "title": MAX_TITLE_CHARS, "body": MAX_BODY_CHARS }),
        },
    ))
}
