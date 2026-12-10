//! The second factor of zone V3: a time-based one-time password (RFC 6238,
//! `ulb_core::zone::verify`), asked once per session. An operator enrols a
//! person with `zone:second-factor`; without an enrolment nobody passes.
//! The admission itself is the key `zones.v3.enter` (#158): without it the
//! page offers only signing out and takes no code, enrolled or not.

use laravel::crypt::Encrypted;
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use ulb_core::Zone;
use ulb_core::zone::{FactorError, Secret, verify};

use super::{ZONE, may_enter};
use crate::models::User;
use crate::registry::Views;

/// Session key holding the ID of the person who passed the second factor.
pub const SESSION_KEY: &str = "zone_v3.factor_user";

/// Message for a wrong, expired, reused or malformed code: one text for all.
pub const WRONG: &str = "Der Code stimmt nicht oder ist abgelaufen.";

/// One person's enrolled second factor; in zone V3 only.
#[model(table = "zone_second_factors")]
pub struct ZoneSecondFactor {
    pub id: u64,
    pub user_id: u64,
    /// The shared secret in Base32, encrypted with the application key.
    #[serde(skip)]
    pub secret: Encrypted<String>,
    /// The last time step used; a code of that step or before is refused.
    pub last_step: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

inventory::submit! {
    Views { bundle: "core", prefix: "/zone", routes, params: &[] }
}

/// The factor's page and form; none in zone N.
fn routes(route: &mut Router) {
    if ZONE == Zone::N {
        return;
    }
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.get("/second-factor", show);
        route.post("/second-factor", store);
    });
}

/// Enrols `user_id` with a new secret, replacing an earlier one, and
/// returns it once for the authenticator app.
///
/// # Errors
///
/// A database error.
pub async fn enrol(user_id: u64) -> laravel::Result<Secret> {
    let secret = Secret::from_bytes(laravel::str::random(32).as_bytes())
        .map_err(|error| laravel::abort_with(500, error.to_string()))?;
    let base32 = secret.to_base32();
    match ZoneSecondFactor::first_where(ZoneSecondFactor::user_id.eq(user_id)).await? {
        Some(mut factor) => {
            update!(factor {
                secret: &base32,
                last_step: None::<u64>
            })
            .await?;
        }
        None => {
            create!(ZoneSecondFactor {
                user_id: user_id,
                secret: &base32,
                last_step: None::<u64>,
            })
            .await?;
        }
    }
    Ok(secret)
}

/// The page that asks for the code. `admitted` is false for a person
/// without the key `zones.v3.enter`, `enrolled` when an operator has not
/// enrolled them; in both cases they can only sign out. Whether an
/// enrolment exists is not shown to someone without the key.
async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let admitted = may_enter(user.id).await?;
    if admitted && session.get::<u64>(SESSION_KEY) == Some(user.id) {
        return Ok(Redirect::to("/").into_response());
    }
    let enrolled = admitted
        && ZoneSecondFactor::first_where(ZoneSecondFactor::user_id.eq(user.id))
            .await?
            .is_some();
    Ok(laravel::inertia::render(
        "zones/SecondFactor",
        laravel::inertia::props! { admitted => admitted, enrolled => enrolled },
    )
    .into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct Code {
    #[validate(required)]
    code: String,
}

/// Failed codes per person: 5 a minute and 20 an hour (against guessing
/// six digits; one try in 10^6 for each of the three accepted steps).
fn throttles(user_id: u64) -> [(String, Limit); 2] {
    [
        (format!("zone-factor:minute:{user_id}"), Limit::per_minute(5)),
        (format!("zone-factor:hour:{user_id}"), Limit::per_hour(20)),
    ]
}

/// Checks the code; on success the session holds the pass, under a new ID.
/// A person without the key `zones.v3.enter` gets `403` before any code is
/// looked at, so they cannot use up or probe the enrolled secret.
async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    form: ValidRequest<Code>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(may_enter(user.id).await?, 403)?;
    let throttles = throttles(user.id);
    for (key, limit) in &throttles {
        rate_limit::check(key, *limit).await??;
    }
    let factor = ZoneSecondFactor::first_where(ZoneSecondFactor::user_id.eq(user.id)).await?;
    let checked = match &factor {
        Some(factor) => Secret::from_base32(&factor.secret).and_then(|secret| {
            let now = u64::try_from(laravel::now().timestamp().as_second()).unwrap_or(0);
            verify(&secret, &form.code, now, factor.last_step)
        }),
        None => Err(FactorError::Wrong),
    };
    let (Some(mut factor), Ok(step)) = (factor, checked) else {
        for (key, limit) in &throttles {
            rate_limit::hit(key, *limit).await?;
        }
        invalid!(code => WRONG);
    };
    update!(factor { last_step: Some(step) }).await?;
    for (key, _) in &throttles {
        rate_limit::clear(key).await?;
    }
    session.regenerate()?;
    session.put(SESSION_KEY, user.id);
    Ok(Redirect::intended(crate::http::handlers::home::show, ()))
}
