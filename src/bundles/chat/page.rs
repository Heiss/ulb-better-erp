//! The chat page of a space, `/chat/spaces/{space_id}`: the slot "Chat"
//! of the space page. It shows the space and names it in the prop `chat`,
//! so the chat column shows that space's chat (`resources/js/shell/chat.ts`).

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;
use ulb_core::space::Slot;

use super::KEY;
use crate::models::User;
use crate::registry::Views;
use crate::spaces::{SpaceSlot, require_visible};

inventory::submit! {
    Views {
        bundle: KEY,
        prefix: "/chat",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/spaces/{space_id}", show);
            });
        },
        params: &[],
    }
}

inventory::submit! {
    SpaceSlot { slot: Slot::Chat, bundle: KEY, path: "/chat/spaces/{space_id}" }
}

/// `GET /chat/spaces/{space_id}`; `404` for a space the user may not see.
async fn show(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Page> {
    let space_id = params.get("space_id").and_then(|raw| raw.parse().ok()).or_abort(404)?;
    let space = require_visible(user.id, space_id).await?;
    Ok(inertia::render(
        "chat/Show",
        props! {
            space => json!({ "id": space.id, "name": space.name }),
            chat => json!({ "space_id": space.id }),
        },
    ))
}
