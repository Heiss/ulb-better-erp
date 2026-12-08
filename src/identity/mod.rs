//! Sign-in through the organisation's identity provider, local accounts and
//! the accounts the provider creates (okf/architecture/identity.md). The
//! rules shared with bundles (account kinds) are in `ulb_core::identity`.

mod endpoints;
mod environments;
mod oidc;
mod throttle;

pub use endpoints::{OidcConfigError, OidcEndpoints, oidc_endpoints};
pub use environments::{LOCAL_ACCOUNT_ENVIRONMENTS, check_local_accounts};
pub use oidc::{NoAccount, OIDC, Oidc, account_for};
pub use throttle::{Throttle, Window, sign_in_throttles};
