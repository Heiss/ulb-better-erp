use laravel::auth::Auth;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use super::login;
use crate::models::User;

/// Signs out: a new session ID and CSRF token, and the browser history of
/// the signed-in pages cannot be restored.
pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(login::show))
}
