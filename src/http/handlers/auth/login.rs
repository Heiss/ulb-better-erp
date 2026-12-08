use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use ulb_core::identity::{self, Throttle, Window};

use super::FAILED;
use crate::config::identity::Identity;
use crate::http::handlers::welcome;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

/// The login page: the identity provider and, in test and demo
/// environments, the form for local accounts.
#[laravel::auth::page(login)]
pub async fn show(identity: Section<Identity>) -> Page {
    inertia::render(
        "auth/Login",
        props! {
            localAccounts => identity.local_accounts,
            oidc => identity.oidc_enabled(),
        },
    )
}

/// Signs in a local account. Failures count against three limits
/// (`ulb_core::identity::sign_in_throttles`); a refused account gets the
/// same answer as a wrong password.
pub async fn store(
    auth: Auth<User>,
    identity: Section<Identity>,
    login: ValidRequest<Login>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(identity.local_accounts, 404)?;

    let throttles = identity::sign_in_throttles(&login.email, &login.request().ip().to_string());
    for throttle in &throttles {
        rate_limit::check(&throttle.key, limit(throttle)).await??;
    }

    let user = auth.validate(&login.email, &login.password).await?;
    let Some(user) = user.filter(|user| user.may_sign_in().is_ok()) else {
        for throttle in &throttles {
            rate_limit::hit(&throttle.key, limit(throttle)).await?;
        }
        invalid!(email => FAILED);
    };

    // Only the pair's counter is cleared: a valid account must not reset the
    // counters of its IP or of other addresses.
    rate_limit::clear(&throttles[0].key).await?;
    auth.login(&user).await?;

    Ok(Redirect::intended(welcome::show, ()))
}

const fn limit(throttle: &Throttle) -> Limit {
    match throttle.window {
        Window::Minute => Limit::per_minute(throttle.max_failures),
        Window::Hour => Limit::per_hour(throttle.max_failures),
    }
}
