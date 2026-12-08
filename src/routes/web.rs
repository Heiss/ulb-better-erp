use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{assigned, auth, home, search};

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

    // Authenticated inside (src/org).
    crate::org::routes(route);
    crate::spaces::routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();

    // Commands, MCP and bundle views register themselves (okf/architecture/registry.md).
    crate::registry::routes(route);
}
