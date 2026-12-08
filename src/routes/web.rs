use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{assigned, home, search};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/assigned", assigned::index);
    route.get("/search", search::index);
    crate::registry::routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
