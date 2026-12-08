use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::config::Section;
use laravel::prelude::*;

use crate::config::identity::Identity;
use crate::http::handlers::welcome;
use crate::identity::{NoAccount, OIDC, account_for};
use crate::models::User;

/// Sends the browser to the identity provider.
pub async fn redirect(identity: Section<Identity>) -> laravel::Result<Redirect> {
    laravel::abort_unless(identity.oidc_enabled(), 404)?;

    social::redirect(Provider::from(OIDC))
}

/// The identity provider's callback: finds or creates the account and signs
/// it in. The session gets a new ID on sign-in.
pub async fn callback(auth: Auth<User>, identity: Section<Identity>) -> laravel::Result<Redirect> {
    laravel::abort_unless(identity.oidc_enabled(), 404)?;

    let profile = match social::user(Provider::from(OIDC)).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(refused("Die Anmeldung wurde abgebrochen.")),
        Err(error) => return Err(error.into()),
    };

    let user = match account_for(&profile).await? {
        Ok(user) => user,
        Err(NoAccount::NoVerifiedEmail) => {
            return Ok(refused(
                "Der Anmeldedienst hat keine bestätigte E-Mail-Adresse übermittelt.",
            ));
        }
        Err(NoAccount::EmailTaken) => {
            return Ok(refused(
                "Für diese E-Mail-Adresse gibt es bereits ein anderes Konto. Bitte wenden Sie sich an die Administration.",
            ));
        }
    };
    if user.may_sign_in().is_err() {
        return Ok(refused("Dieses Konto ist für die Anmeldung gesperrt."));
    }

    auth.login(&user).await?;

    Ok(Redirect::intended(welcome::show, ()))
}

fn refused(message: &str) -> Redirect {
    Redirect::to("/login").with("status", message)
}
