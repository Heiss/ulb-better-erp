//! Quick switch between the demo accounts (okf/ops/preview.md): in a demo
//! instance anyone looking at it signs in as any local account with one
//! click, to see what each role sees. Only where local accounts are allowed
//! and on ([`enabled`]); everywhere else the route answers `404` and the
//! shell gets no list.

use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};
use ulb_core::registry::CORE;

use super::environments::LOCAL_ACCOUNT_ENVIRONMENTS;
use crate::config::identity::Identity;
use crate::models::User;
use crate::registry::Views;

/// The most accounts the switch offers; a demo has a handful.
pub const MAX_ACCOUNTS: usize = 50;

inventory::submit! {
    Views {
        bundle: CORE,
        prefix: "/demo",
        routes: |route| {
            route.post("/switch", switch);
        },
        params: &[],
    }
}

/// Whether the switch exists: local accounts on, in an environment that
/// allows them. Production refuses to start with local accounts, so this
/// is the same rule twice, on purpose.
#[must_use]
pub fn enabled(local_accounts: bool, app_env: &str) -> bool {
    local_accounts && LOCAL_ACCOUNT_ENVIRONMENTS.contains(&app_env)
}

fn enabled_here() -> bool {
    let config = laravel::config();
    enabled(config.section::<Identity>().local_accounts, config.app.env.as_str())
}

/// The accounts to switch to, for the shell and the login page: local
/// accounts that may sign in, oldest first. `None` where the switch does
/// not exist, so the prop is absent there.
///
/// # Errors
///
/// Fails when the accounts cannot be read.
pub async fn accounts() -> laravel::Result<Option<Vec<Value>>> {
    if !enabled_here() {
        return Ok(None);
    }
    // Bounded in SQL: a load test creates hundreds of accounts, and this runs on every page.
    let users = User::query()
        .filter(User::password.is_not_null() & User::disabled_at.is_null())
        .order_by(User::id)
        .limit(4 * MAX_ACCOUNTS as u64)
        .get()
        .await?;
    Ok(Some(
        users
            .into_iter()
            .filter(|user| user.password.is_some() && user.may_sign_in().is_ok())
            .take(MAX_ACCOUNTS)
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
            .collect(),
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct Switch {
    #[validate(required)]
    pub account: u64,
}

/// Signs in as the chosen account and opens the start page.
async fn switch(auth: Auth<User>, Valid(input): Valid<Switch>) -> laravel::Result<Redirect> {
    laravel::abort_unless(enabled_here(), 404)?;
    let user = User::find(input.account).await?;
    let Some(user) = user.filter(|user| user.password.is_some() && user.may_sign_in().is_ok()) else {
        return Err(laravel::abort(404));
    };
    auth.login(&user).await?;
    Ok(Redirect::to("/"))
}

#[cfg(test)]
mod tests {
    use super::enabled;

    #[test]
    fn the_switch_exists_only_with_local_accounts_in_their_environments() {
        for env in ["local", "testing", "demo"] {
            assert!(enabled(true, env), "{env}");
            assert!(!enabled(false, env), "{env}");
        }
        for env in ["production", "staging", "preview", "Demo", ""] {
            assert!(!enabled(true, env), "{env}");
        }
    }
}
