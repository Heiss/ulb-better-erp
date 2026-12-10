use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{assigned, auth, csp_reports, home, search};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::login::show);
        route.post("/login", auth::login::store);
        route.get("/auth/oidc/redirect", auth::oidc::redirect);
        route.get("/auth/oidc/callback", auth::oidc::callback);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.get("/assigned", assigned::index);
        route.get("/search", search::index);
        route.post("/logout", auth::logout::destroy);
    });

    crate::spaces::routes(route);

    // Browsers post violation reports without a session token (#272). The
    // route stays in the web group (its middleware reads the session); an
    // anonymous report starts a session like any guest page does.
    route
        .post(ulb_core::csp::REPORT_PATH, csp_reports::store)
        .without_middleware::<PreventRequestForgery>();

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();

    // Commands, MCP and bundle views register themselves (okf/architecture/registry.md).
    crate::registry::routes(route);
}
