//! The two checks of zone V3 on every request (`ulb_core::zone::access`):
//! the network filter for every route, before anything else, and the second
//! factor once per session and the role check in the `web` group. In zone
//! N both pass.

use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use ulb_core::Zone;
use ulb_core::zone::{Access, FACTOR_PATH, PathKind, Visit, Visitor, access};

use super::{SESSION_KEY, ZONE, may_enter, settings};
use crate::models::User;

/// Refuses (`403`) every request from outside zone V3's networks, the
/// health check excepted. Global middleware, first of all.
#[middleware]
pub async fn zone_networks(request: Request, next: Next) -> laravel::Result<Response> {
    if ZONE == Zone::N {
        return Ok(next.run(request).await);
    }
    let visit = Visit {
        ip_allowed: settings()?.allowed.contains(request.ip()),
        visitor: Visitor::Guest,
        factor_passed: false,
        path: PathKind::of(request.path()),
    };
    if access(ZONE, visit) == Access::Refuse {
        return Err(laravel::abort_with(403, "outside the networks of zone V3"));
    }
    Ok(next.run(request).await)
}

/// Sends a signed-in person who has not passed the second factor in this
/// session, or who lacks the key `zones.v3.enter` (#158, checked on every
/// request so a revoked role ends access at once), to the factor page;
/// `/api` and `/mcp` answer `403`. The pass is stored with the person's
/// ID, so it does not carry over to another sign-in.
#[middleware]
pub async fn second_factor(request: Request, next: Next) -> laravel::Result<Response> {
    if ZONE == Zone::N {
        return Ok(next.run(request).await);
    }
    let user: Option<User> = request.user().await?;
    let (visitor, passed) = match &user {
        Some(user) => (
            if may_enter(user.id).await? {
                Visitor::Admitted
            } else {
                Visitor::WithoutRight
            },
            request.session()?.get::<u64>(SESSION_KEY) == Some(user.id),
        ),
        None => (Visitor::Guest, false),
    };
    if visitor == Visitor::WithoutRight && passed {
        // The pass ends with the right; a role given back asks again.
        request.session()?.forget(SESSION_KEY);
    }
    let visit = Visit {
        ip_allowed: true,
        visitor,
        factor_passed: passed,
        path: PathKind::of(request.path()),
    };
    match access(ZONE, visit) {
        Access::Pass => Ok(next.run(request).await),
        Access::Refuse => Err(laravel::abort_with(403, "second factor of zone V3 required")),
        Access::AskFactor => Ok(Redirect::to(FACTOR_PATH).into_response()),
    }
}
