//! Operator command: enrol a person's second factor in zone V3. Until roles
//! (#9) exist, the enrolment is also the admission to zone V3.

use laravel::console::{Console, command};
use ulb_core::Zone;

use super::{ZONE, enrol};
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
    Ok(0)
}
