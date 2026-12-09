//! Every page of the application (#122): each `GET` route that runs the
//! Inertia middleware, visited the ways a person can reach it. Shared by
//! `tests/zones.rs` (zone N: no band) and `tests/zones_v3.rs` (zone V3: the
//! band on every page, the sign-in page and the error page included).
#![allow(dead_code)]

use std::collections::BTreeMap;

use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Type name of the middleware that shares the props of every page.
const INERTIA: &str = "app::http::middleware::handle_inertia_requests::HandleInertiaRequests";

/// A path no route answers; the fallback renders the error page.
pub const MISSING: &str = "/no-such-page";

/// The paths of every page route, parameters filled with `1` (a missing
/// record shows the error page, also a page), plus [`MISSING`] for the
/// fallback. Deterministic: registration order.
pub fn page_paths(app: &Application) -> Vec<String> {
    app.routes()
        .iter()
        .filter(|route| route.middleware.iter().any(|name| name == INERTIA))
        .filter(|route| route.methods.iter().any(|method| method == "GET" || method == "ANY"))
        .map(|route| {
            if route.uri.starts_with("/{fallback") {
                return MISSING.to_owned();
            }
            route
                .uri
                .split('/')
                .map(|part| if part.starts_with('{') { "1" } else { part })
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

/// How a person reaches a page: as guest, or signed in with a session.
pub struct Visitor<'a> {
    pub user: Option<&'a User>,
    pub session: Value,
}

impl<'a> Visitor<'a> {
    pub fn guest() -> Self {
        Self {
            user: None,
            session: Value::Object(Default::default()),
        }
    }

    pub fn signed_in(user: &'a User, session: Value) -> Self {
        Self {
            user: Some(user),
            session,
        }
    }
}

/// Visits every page path as every visitor; for each answer that is an HTML
/// page (not a redirect, not JSON), the shared prop `zone`. Panics when an
/// HTML answer is no Inertia page: every page goes through the shell props.
pub async fn zone_of_every_page(app: &Application, visitors: &[Visitor<'_>]) -> BTreeMap<String, Vec<Value>> {
    let mut zones: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for path in page_paths(app) {
        for visitor in visitors {
            let mut request = app.get(path.as_str()).with_session(visitor.session.clone());
            if let Some(user) = visitor.user {
                request = request.acting_as(user);
            }
            let response = request.await;
            let html = response
                .header("content-type")
                .is_some_and(|kind| kind.starts_with("text/html"));
            if response.header("location").is_some() || !html {
                continue;
            }
            let page = response.assert_inertia();
            let zone = page.prop("zone").cloned().unwrap_or(Value::Null);
            zones.entry(path.clone()).or_default().push(zone);
        }
    }
    zones
}
