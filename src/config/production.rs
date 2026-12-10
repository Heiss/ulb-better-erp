//! Settings refused outside development (#267, production readiness review
//! 2026-12-10).

/// The `APP_ENV` values in which `APP_DEBUG=true` may run: the framework's
/// debug page shows backtraces and source paths.
pub const DEBUG_ENVIRONMENTS: [&str; 2] = ["local", "testing"];

/// Refuses `APP_DEBUG=true` outside [`DEBUG_ENVIRONMENTS`].
///
/// # Errors
///
/// The message to stop the start with.
pub fn check_debug(app_env: &str, debug: bool) -> Result<(), String> {
    if !debug || DEBUG_ENVIRONMENTS.contains(&app_env) {
        return Ok(());
    }
    Err(format!(
        "APP_DEBUG=true is allowed only with APP_ENV {}, not `{app_env}`: the debug page shows backtraces and source paths",
        DEBUG_ENVIRONMENTS.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_runs_only_in_development() {
        for env in DEBUG_ENVIRONMENTS {
            assert_eq!(check_debug(env, true), Ok(()), "{env}");
        }
        for env in ["production", "demo", "staging", "preview", "Local", ""] {
            assert_eq!(check_debug(env, false), Ok(()), "{env}");
            let error = check_debug(env, true).expect_err(env);
            assert!(error.contains(&format!("not `{env}`")), "{error}");
        }
    }
}
