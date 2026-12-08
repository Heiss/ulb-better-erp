//! The page of one artifact's references, `/references/{reference}`: its
//! badge and its links on both sides. It is the "groß öffnen" target of
//! types without a page of their own; the forms call the same functions
//! as the commands.

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use ulb_core::registry::CORE;

use super::links::{Refusal, link, links_of, unlink};
use crate::models::User;
use crate::registry::Views;

inventory::submit! {
    Views {
        bundle: CORE,
        prefix: "/references",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/{reference}", show);
                route.post("/{reference}/links", store);
                route.delete("/{reference}/links/{to}", destroy);
            });
        },
    }
}

/// Longest ID typed into the form: prefix (6), dash, number (15).
const MAX_ID_CHARS: usize = 22;

#[laravel::input]
#[validate(authenticated)]
pub struct NewLink {
    #[validate(required, max_length(22))]
    pub to: String,
}

async fn show(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Page> {
    let reference = params.get("reference").cloned().unwrap_or_default();
    let (badge, links) = links_of(user.id, &reference).await?.map_err(|_| super::not_found())?;
    Ok(inertia::render(
        "references/Show",
        props! { badge => badge, links => links },
    ))
}

async fn store(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
    Valid(input): Valid<NewLink>,
) -> laravel::Result<Redirect> {
    let reference = params.get("reference").cloned().unwrap_or_default();
    let to: String = input.to.trim().chars().take(MAX_ID_CHARS).collect();
    match link(user.id, &reference, &to).await? {
        Ok(_) => Ok(Redirect::back()),
        Err(Refusal::NotFound) => {
            // The page itself may be hidden too: then the whole answer is 404.
            if links_of(user.id, &reference).await?.is_err() {
                return Err(super::not_found());
            }
            invalid!(to => "Kein sichtbarer Eintrag mit dieser Nummer.");
        }
        Err(Refusal::Invalid(text)) => {
            invalid!(to => german(text));
        }
    }
}

async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Redirect> {
    let reference = params.get("reference").cloned().unwrap_or_default();
    let to = params.get("to").cloned().unwrap_or_default();
    unlink(user.id, &reference, &to).await?.map_err(Refusal::into_error)?;
    Ok(Redirect::back())
}

/// German text of a refusal for the form.
fn german(text: &str) -> &'static str {
    match text {
        super::links::SELF_LINK => "Ein Eintrag kann nicht mit sich selbst verknüpft werden.",
        _ => "Diese Einträge sind schon verknüpft.",
    }
}
