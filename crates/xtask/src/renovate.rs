//! `cargo xtask renovate-alive`: whether Renovate still runs on the
//! repository, judged by its Dependency Dashboard issue.
//!
//! Found 2026-12-11 (dependency review): `renovate.json` had been in the
//! repository since the start, but the Renovate app was never installed on
//! the organisation, so no update pull request and no dashboard ever
//! appeared; `laravel-rust` 0.3 and Rust 1.100 went unnoticed. The daily
//! dependency check (`dependencies.yml`) now fails when the dashboard is
//! missing or older than a week.

use serde_json::Value;

/// Title of the issue Renovate keeps up to date (`config:recommended`).
pub const DASHBOARD: &str = "Dependency Dashboard";

/// Checks the open issues of Renovate's bot, as `gh issue list --json
/// title,updatedAt` prints them, against `since` (an RFC 3339 time in UTC,
/// `YYYY-MM-DDTHH:MM:SSZ`, the form GitHub uses, so strings compare in time
/// order).
///
/// # Errors
///
/// One line when the list is not a JSON array, the dashboard is missing, or it
/// was last updated before `since`.
pub fn check(issues: &Value, since: &str) -> Result<(), String> {
    let issues = issues.as_array().ok_or("expected a JSON array of issues")?;
    let dashboard = issues
        .iter()
        .find(|issue| issue["title"].as_str() == Some(DASHBOARD))
        .ok_or_else(|| {
            format!(
                "no open \"{DASHBOARD}\" issue of Renovate: the Renovate app does not run on this repository \
                 (the owner installs it, okf/ops/ci.md)"
            )
        })?;
    let updated = dashboard["updatedAt"].as_str().unwrap_or("");
    if updated < since {
        return Err(format!(
            "the \"{DASHBOARD}\" was last updated at {updated:?}, before {since}: Renovate has stopped running"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_fresh_dashboard_passes() {
        let issues = json!([
            {"title": "Update rust crate serde", "updatedAt": "2026-01-01T00:00:00Z"},
            {"title": "Dependency Dashboard", "updatedAt": "2026-12-10T05:00:00Z"},
        ]);
        assert_eq!(check(&issues, "2026-12-04T05:00:00Z"), Ok(()));
        assert_eq!(check(&issues, "2026-12-10T05:00:00Z"), Ok(()));
    }

    #[test]
    fn a_missing_dashboard_fails() {
        let error = check(
            &json!([{"title": "Other", "updatedAt": "2026-12-10T05:00:00Z"}]),
            "2026-12-04T05:00:00Z",
        )
        .unwrap_err();
        assert!(error.starts_with("no open \"Dependency Dashboard\" issue"), "{error}");
        assert!(check(&json!([]), "x").is_err());
    }

    #[test]
    fn a_stale_dashboard_fails() {
        let issues = json!([{"title": "Dependency Dashboard", "updatedAt": "2026-12-03T23:59:59Z"}]);
        assert_eq!(
            check(&issues, "2026-12-04T00:00:00Z"),
            Err(
                "the \"Dependency Dashboard\" was last updated at \"2026-12-03T23:59:59Z\", before \
                 2026-12-04T00:00:00Z: Renovate has stopped running"
                    .to_owned()
            )
        );
        let no_time = json!([{"title": "Dependency Dashboard"}]);
        assert!(check(&no_time, "2026-12-04T00:00:00Z").is_err());
    }

    #[test]
    fn a_list_that_is_not_an_array_fails() {
        assert_eq!(
            check(&json!({}), "x"),
            Err("expected a JSON array of issues".to_owned())
        );
    }
}
