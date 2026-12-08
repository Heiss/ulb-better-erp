//! Pages of the application shell (issue #15): start page, "Mir zugewiesen", search.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

/// Longest search term kept; matches the input's `maxLength`.
const MAX_QUERY_CHARS: usize = 200;

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

pub async fn home() -> Page {
    inertia::render("Home", props! {})
}

pub async fn assigned() -> Page {
    inertia::render("Assigned", props! {})
}

pub async fn search(Query(input): Query<SearchQuery>) -> Page {
    let query: String = input.q.unwrap_or_default().chars().take(MAX_QUERY_CHARS).collect();
    inertia::render("Search", props! { query => query })
}
