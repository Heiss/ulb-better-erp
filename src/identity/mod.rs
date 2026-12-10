//! Sign-in through the organisation's identity provider, local accounts and
//! the accounts the provider creates (okf/architecture/identity.md).

pub mod account;
pub mod demo;
mod endpoints;
pub mod environments;
mod load_accounts;
mod oidc;
mod throttle;
pub(crate) mod user_create;

pub use endpoints::{OidcConfigError, OidcEndpoints, oidc_endpoints};
pub use environments::{LOCAL_ACCOUNT_ENVIRONMENTS, check_local_accounts, check_sign_in_available};
pub use oidc::{NoAccount, OIDC, Oidc, account_for};
pub use throttle::{Throttle, Window, sign_in_throttles};
