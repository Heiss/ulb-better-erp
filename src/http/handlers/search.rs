use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

/// Longest search term kept; matches the input's `maxLength`, so a pasted text cannot blow up the page.
const MAX_QUERY_CHARS: usize = 200;

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

/// Hits come with the search over artifacts (G4 in okf/requirements/conflicts.md).
pub async fn index(Query(input): Query<SearchQuery>) -> Page {
    let query: String = input.q.unwrap_or_default().chars().take(MAX_QUERY_CHARS).collect();
    inertia::render("Search", props! { query => query })
}
