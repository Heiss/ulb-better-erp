use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::http::handlers::auth::login;
use crate::models::User;

/// Signs out a session whose account was disabled or may no longer sign in,
/// on its next request (I7 in okf/architecture/identity.md).
#[middleware]
pub async fn sign_out_refused_accounts(
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.may_sign_in().is_err()
    {
        auth.logout().await?;
        inertia.clear_history();
        return Ok(redirect!(login::show)
            .with("status", crate::http::handlers::auth::BLOCKED)
            .into_response());
    }

    Ok(next.run(request).await)
}
