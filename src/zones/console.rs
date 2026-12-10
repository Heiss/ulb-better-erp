//! Operator command: enrol a person's second factor in zone V3. The
//! admission is the key `zones.v3.enter` (#158); the command says when the
//! person lacks it.

use laravel::console::{Console, command};
use ulb_core::Zone;

use super::{ZONE, enrol, may_enter};
use crate::identity::account::normalize_email;
use crate::models::User;

/// Issuer shown in authenticator apps.
const ISSUER: &str = "ULB ERP V3";

/// Enrol (or renew) the second factor of zone V3 for an account; prints
/// the secret once, for the person's authenticator app.
#[command("zone:second-factor")]
pub async fn zone_second_factor(
    /// The account's email address.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    if ZONE == Zone::N {
        console.error("Zone N has no second factor; run this in zone V3.");
        return Ok(1);
    }
    let email = normalize_email(&email);
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No account for `{email}`."));
        return Ok(1);
    };
    let secret = enrol(user.id).await?;
    console.success(format!(
        "Second factor of `{email}` enrolled; an earlier one no longer works."
    ));
    console.line(format!("Secret: {}", secret.to_base32()));
    console.line(secret.otpauth_uri(ISSUER, &email));
    if !may_enter(user.id).await? {
        console.warn(format!(
            "`{email}` holds no role with `{}`; the code alone does not admit to zone V3.",
            ulb_core::zone::ENTER_V3
        ));
    }
    Ok(0)
}

/// Zone V3: reads one path of zone N's API with V3's read-only token and
/// prints the answer, so an operator (and the Compose smoke in CI) checks
/// that V3 reaches N's API at `ZONE_N_API_URL` (#213). Only `GET`, only
/// below `/api/`, as `zones::n_api::get`.
#[command("zone:n-api")]
pub async fn zone_n_api(
    /// A path below `/api/` of zone N, such as `/api/org/kinds`.
    path: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    if ZONE == Zone::N {
        console.error("Zone N does not read its own API this way; run this in zone V3.");
        return Ok(1);
    }
    match super::n_api::get(&path, &[]).await {
        Ok(answer) => {
            console.line(answer.to_string());
            Ok(0)
        }
        Err(error) => {
            console.error(format!("zone N's API: {error}"));
            Ok(1)
        }
    }
}
