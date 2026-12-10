//! `gitlab:health` on the console: the same check as the command
//! `gitlab_sync.health` (#18), for an operator without a browser.

use laravel::console::{Console, command};

// The bundle's demo set (`okf/ops/demo-and-maintenance.md`). Declared here
// and not in `mod.rs`, which the open slice #19 changes: no shared line.
#[path = "demo.rs"]
mod demo;
use ulb_bundle_gitlab_sync::health::State;

use super::commands::current_health;

/// Check the GitLab connection: settings, token, version, edition, root group.
#[command("gitlab:health")]
pub async fn gitlab_health(console: &mut Console) -> laravel::Result<u8> {
    let health = current_health().await;
    let place = health.url.as_deref().unwrap_or("-");
    let version = health.version.as_deref().unwrap_or("-");
    let line = format!("GitLab {place} (version {version}): {:?}", health.state);
    for problem in &health.problems {
        console.warn(problem.clone());
    }
    match health.state {
        State::Ok => console.success(line),
        State::NotConfigured => {
            console.info("GitLab is not configured (GITLAB_URL, GITLAB_TOKEN_FILE, GITLAB_ROOT_GROUP).")
        }
        State::Degraded | State::Failing | State::Misconfigured => console.error(line),
    }
    Ok(u8::from(!matches!(health.state, State::Ok | State::NotConfigured)))
}
