//! Sign-in through the organisation's identity provider and the accounts it
//! creates (okf/architecture/identity.md).

mod oidc;

pub use oidc::{NoAccount, OIDC, Oidc, account_for};
