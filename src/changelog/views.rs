//! The page "Änderungen" (CHG-02, CHG-03, CHG-06).

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use ulb_core::registry::CORE;

use crate::registry::Views;

inventory::submit! {
    Views {
        bundle: CORE,
        prefix: "/aenderungen",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/", show);
            });
        },
        params: &[],
    }
}

async fn show() -> Page {
    inertia::render("changelog/Index", props! { changelog => super::current() })
}
