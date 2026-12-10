//! The web doors of the flag: the button "möglicherweise V4" posts to
//! `/v4-flags`, the review role works on `/v4-flags`. The forms call the
//! same functions as the commands.

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use ulb_core::registry::CORE;

use super::{Refusal, delete, flag, flagged, lower};
use crate::models::User;
use crate::registry::Views;

inventory::submit! {
    Views {
        bundle: CORE,
        prefix: "/v4-flags",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/", index);
                route.post("/", store);
                route.post("/{reference}/delete", destroy);
                route.post("/{reference}/lower", lower_to);
            });
        },
        params: &[],
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewFlag {
    /// `ulb_core::reference::MAX_ID_LEN`.
    #[validate(required, max_length(22))]
    pub reference: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Lowering {
    #[validate(required, max_length(2))]
    pub class: String,
}

async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let flags = flagged(user.id).await?.map_err(Refusal::into_error)?;
    Ok(inertia::render("v4/Index", props! { flags => flags }))
}

/// Message after a flag; the start page shows it, because the flagged
/// page is gone for the user who flagged it.
pub const FLAGGED: &str = "Danke. Der Eintrag ist ausgeblendet, bis die Prüfung entschieden hat.";

/// Message when the review role presses the button on a flagged artifact.
pub const FLAGGED_ALREADY: &str = "Der Eintrag ist schon markiert und wartet auf die Prüfung.";

/// Flags and leaves the page, which the user no longer sees, for the start
/// page. The review role still sees a flagged artifact: a second press
/// returns to it with a message instead of an error page.
async fn store(Authenticated(user): Authenticated<User>, Valid(input): Valid<NewFlag>) -> laravel::Result<Redirect> {
    match flag(user.id, &input.reference).await? {
        Ok(_) => Ok(Redirect::to("/").with("status", FLAGGED)),
        Err(Refusal::AlreadyFlagged) => Ok(Redirect::back().with("status", FLAGGED_ALREADY)),
        Err(refusal) => Err(refusal.into_error()),
    }
}

async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Redirect> {
    let reference = params.get("reference").cloned().unwrap_or_default();
    delete(user.id, &reference).await?.map_err(Refusal::into_error)?;
    Ok(Redirect::to("/v4-flags"))
}

async fn lower_to(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
    Valid(input): Valid<Lowering>,
) -> laravel::Result<Redirect> {
    let reference = params.get("reference").cloned().unwrap_or_default();
    lower(user.id, &reference, &input.class)
        .await?
        .map_err(Refusal::into_error)?;
    Ok(Redirect::to("/v4-flags"))
}
