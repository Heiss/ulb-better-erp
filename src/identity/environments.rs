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
}
