use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::shell;

pub fn routes(route: &mut Router) {
    route.get("/", shell::home);
    route.get("/assigned", shell::assigned);
    route.get("/search", shell::search);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
