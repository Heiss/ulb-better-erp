//! `load:accounts`: the local accounts the load test signs in with
//! (issue #184, okf/ops/load-test.md). Only where local accounts are
//! allowed (`local`, `testing`, `demo`).

use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::model::{create, update};

use super::LOCAL_ACCOUNT_ENVIRONMENTS;
use super::account::AccountKind;
use super::user_create::{MIN_PASSWORD_CHARS, read_password_file};
use crate::models::User;
use crate::org::{join, unit_by_ref};

/// The most accounts one call creates.
pub const MAX_LOAD_ACCOUNTS: u32 = 100_000;

/// The address of load account `n` (from 1): `<prefix>-<n>@example.test`.
/// The load test (`ulb-load --accounts-prefix`) builds the same addresses.
#[must_use]
pub fn load_account_email(prefix: &str, n: u32) -> String {
    format!("{prefix}-{n}@example.test")
}

/// A prefix is 1 to 32 characters of a-z, 0-9 and `-`.
#[must_use]
pub fn is_load_prefix(prefix: &str) -> bool {
    (1..=32).contains(&prefix.len())
        && prefix
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Create `count` staff accounts `<prefix>-1@example.test` … that share one
/// password, for the load test. Runs again without harm: an existing load
/// account gets the new password. With `--team` every account becomes a
/// member with the role "Leitung", so the load test can write in its space.
#[command("load:accounts")]
pub async fn load_accounts(
    /// How many accounts, 1 to 100000.
    count: u32,
    /// A file holding the shared password, such as a Docker secret.
    #[arg(long)]
    password_file: PathBuf,
    /// The first part of every address.
    #[arg(long, default_value = "load")]
    prefix: String,
    /// The team (unit id or exact, unique name) the accounts lead.
    #[arg(long)]
    team: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let env = laravel::config().app.env.clone();
    if !LOCAL_ACCOUNT_ENVIRONMENTS.contains(&env.as_str()) {
        console.error(format!(
            "Load accounts only with APP_ENV {}, not `{env}`.",
            LOCAL_ACCOUNT_ENVIRONMENTS.join(", ")
        ));
        return Ok(1);
    }
    if !(1..=MAX_LOAD_ACCOUNTS).contains(&count) {
        console.error(format!("The count is 1 to {MAX_LOAD_ACCOUNTS}."));
        return Ok(1);
    }
    if !is_load_prefix(&prefix) {
        console.error("`--prefix`: 1 to 32 characters of a-z, 0-9 and -.");
        return Ok(1);
    }
    let team = match team {
        None => None,
        Some(reference) => match unit_by_ref(&reference).await? {
            Ok(unit) => Some(unit),
            Err(problem) => {
                console.error(problem);
                return Ok(1);
            }
        },
    };
    let password = read_password_file(&password_file).await?;
    if password.chars().count() < MIN_PASSWORD_CHARS {
        console.error(format!("The password needs at least {MIN_PASSWORD_CHARS} characters."));
        return Ok(1);
    }

    // Hashed once: bcrypt for every account would take minutes.
    let hash = laravel::hash::make(&password).await?;
    let (mut created, mut renewed) = (0_u32, 0_u32);
    for n in 1..=count {
        let email = load_account_email(&prefix, n);
        let user = if let Some(mut existing) = User::first_where(User::email.eq(&email)).await? {
            update!(existing {
                password: hash.clone(),
                kind: AccountKind::Staff.as_str()
            })
            .await?;
            renewed += 1;
            existing
        } else {
            created += 1;
            create!(User {
                name: format!("Last {n}"),
                email: &email,
                email_verified_at: laravel::now(),
                password: hash.clone(),
                kind: AccountKind::Staff.as_str(),
            })
            .await?
        };
        if let Some(team) = &team {
            join(team, user.id, true).await?;
        }
    }

    console.success(format!(
        "{count} load accounts {} to {}: {created} created, {renewed} with a new password.",
        load_account_email(&prefix, 1),
        load_account_email(&prefix, count)
    ));
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_count_from_one() {
        assert_eq!(load_account_email("load", 1), "load-1@example.test");
        assert_eq!(load_account_email("ci-load", 20), "ci-load-20@example.test");
    }

    #[test]
    fn prefixes_are_short_lower_case_words() {
        for good in ["load", "ci-load", "a", "x9", &"a".repeat(32)] {
            assert!(is_load_prefix(good), "{good}");
        }
        for bad in ["", "Load", "load_1", "lo ad", "ä", &"a".repeat(33), "a@b"] {
            assert!(!is_load_prefix(bad), "{bad}");
        }
    }
}
