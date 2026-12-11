//! The page "Erklärung zur Barrierefreiheit" (#240, BITV NRW, EN 301 549
//! V4.1.1 clause 12.1.1; okf/design/standards.md). Reachable signed out:
//! people must find it before they can sign in.

use laravel::inertia::{self, Page, props};
use ulb_core::registry::CORE;

use crate::registry::Views;

inventory::submit! {
    Views {
        bundle: CORE,
        prefix: "/barrierefreiheit",
        routes: |route| {
            route.get("/", show);
        },
        params: &[],
    }
}

async fn show() -> Page {
    inertia::render("accessibility/Statement", props! {})
}
