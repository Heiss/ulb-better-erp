//! Demo set `core-identity`: the demo accounts. Invented names, addresses
//! of the reserved domain `example.org` (GEN-01). A new account gets the
//! demo password of the run; an existing one keeps its password unless the
//! run was given `--password-file`.

use laravel::model::{create, update};
use laravel::prelude::*;

use super::account::AccountKind;
use crate::models::User;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// The administrator of the demo organisation.
pub const ADMIN: &str = "admin@example.org";

/// Name and address of every demo account; `core-org` and `core-roles`
/// place them in the organisation.
pub const ACCOUNTS: [(&str, &str); 6] = [
    ("Demo Admin", ADMIN),
    ("Anna Weber", "anna.weber@example.org"),
    ("Ben Schulz", "ben.schulz@example.org"),
    ("Clara Hoffmann", "clara.hoffmann@example.org"),
    ("David Krüger", "david.krueger@example.org"),
    ("Eva Lindner", "eva.lindner@example.org"),
];

/// What `demo:seed` prints about the accounts.
pub const ACCOUNTS_HINT: &str = "admin@example.org (Administration), anna.weber@example.org (Leitung Abteilung 1.1), \
    ben.schulz@example.org, clara.hoffmann@example.org, david.krueger@example.org, eva.lindner@example.org";

inventory::submit! {
    DemoSet {
        key: "core-identity",
        depends_on: &[],
        description: "Demo accounts (staff, local password)",
        seed: seed_accounts,
    }
}

fn seed_accounts(context: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async move {
        for (name, email) in ACCOUNTS {
            if let Some(mut existing) = User::first_where(User::email.eq(email)).await? {
                if !context.renew_passwords {
                    continue;
                }
                update!(existing {
                    password: context.password.clone()
                })
                .await?;
            } else {
                create!(User {
                    name: name,
                    email: email,
                    email_verified_at: laravel::now(),
                    password: context.password.clone(),
                    kind: AccountKind::Staff.as_str(),
                })
                .await?;
            }
        }
        Ok(())
    })
}

/// The demo account with `email`.
///
/// # Errors
///
/// `500` when `core-identity` has not run.
pub async fn account(email: &str) -> laravel::Result<User> {
    User::first_where(User::email.eq(email)).await?.or_abort(500)
}
