//! Where local accounts with passwords may be switched on (I10 in
//! okf/architecture/identity.md).

/// The `APP_ENV` names in which `AUTH_LOCAL_ACCOUNTS=true` is allowed. Any
/// other name, `production` and `staging` included, refuses to start.
pub const LOCAL_ACCOUNT_ENVIRONMENTS: [&str; 3] = ["local", "testing", "demo"];

/// Checks the local-accounts switch against the environment.
///
/// # Errors
///
/// Returns the message to stop the start with.
pub fn check_local_accounts(enabled: bool, app_env: &str) -> Result<(), String> {
    if !enabled || LOCAL_ACCOUNT_ENVIRONMENTS.contains(&app_env) {
        return Ok(());
    }
    Err(format!(
        "AUTH_LOCAL_ACCOUNTS=true is allowed only with APP_ENV {}, not `{app_env}`",
        LOCAL_ACCOUNT_ENVIRONMENTS.join(", ")
    ))
}

/// Refuses a production start on a public address in which nobody could
/// sign in: local accounts are refused there, so the identity provider must
/// be configured (#270). A loopback `APP_URL` stays allowed, so that
/// `docker compose up` with its defaults still starts.
///
/// # Errors
///
/// Returns the message to stop the start with.
pub fn check_sign_in_available(app_env: &str, app_url: &str, local_accounts: bool, oidc: bool) -> Result<(), String> {
    if app_env != ulb_core::secure_cookie::PRODUCTION
        || local_accounts
        || oidc
        || ulb_core::secure_cookie::is_loopback(app_url)
    {
        return Ok(());
    }
    Err(format!(
        "APP_ENV=production on `{app_url}` without a sign-in: set OIDC_AUTHORIZE_URL, OIDC_TOKEN_URL, \
         OIDC_USERINFO_URL, OIDC_CLIENT_ID and OIDC_CLIENT_SECRET_FILE (production.env.example)"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_accounts_are_allowed_only_in_test_and_demo_environments() {
        for env in ["local", "testing", "demo"] {
            assert_eq!(check_local_accounts(true, env), Ok(()), "{env}");
        }
        for env in ["production", "staging", "preview", "Demo", ""] {
            let error = check_local_accounts(true, env).expect_err(env);
            assert!(error.contains(&format!("not `{env}`")), "{error}");
        }
    }

    #[test]
    fn switched_off_local_accounts_are_fine_everywhere() {
        assert_eq!(check_local_accounts(false, "production"), Ok(()));
    }

    #[test]
    fn a_public_production_start_needs_a_sign_in() {
        let public = "https://erp.example.test";
        assert!(check_sign_in_available("production", public, false, false).is_err());
        assert_eq!(check_sign_in_available("production", public, false, true), Ok(()));
        assert_eq!(
            check_sign_in_available("production", "http://localhost:8000", false, false),
            Ok(())
        );
        for env in ["demo", "local", "testing"] {
            assert_eq!(check_sign_in_available(env, public, false, false), Ok(()), "{env}");
        }
        let error = check_sign_in_available("production", public, false, false).unwrap_err();
        assert!(error.contains("OIDC_CLIENT_ID"), "{error}");
    }
}
