//! What the operator sees about the GitLab connection (#18): whether it is
//! configured, whether GitLab answers with the token, its version and
//! edition, and whether the root group exists. Never the token.

use serde::{Deserialize, Serialize};

use crate::api::{self, Failure, Transport};
use crate::settings::Settings;

/// The overall state, worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The settings or the token file are wrong.
    Misconfigured,
    /// GitLab does not answer, refuses the token or lacks the root group.
    Failing,
    /// Works, but not as required (GRD-03: no enterprise edition).
    Degraded,
    /// Works.
    Ok,
    /// No GitLab is configured.
    NotConfigured,
}

/// The health check's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Health {
    /// The overall state.
    pub state: State,
    /// The instance's base URL, when configured.
    pub url: Option<String>,
    /// The department's group, when configured.
    pub root_group: Option<String>,
    /// GitLab's version, such as `18.6.1-ee`, when it answered.
    pub version: Option<String>,
    /// GitLab's revision, when it answered.
    pub revision: Option<String>,
    /// Whether GitLab is an enterprise edition, when it answered.
    pub enterprise: Option<bool>,
    /// What is wrong, one sentence each.
    pub problems: Vec<String>,
}

impl Health {
    fn empty(state: State, settings: Option<&Settings>) -> Self {
        Self {
            state,
            url: settings.map(|settings| settings.url.clone()),
            root_group: settings.map(|settings| settings.root_group.clone()),
            version: None,
            revision: None,
            enterprise: None,
            problems: Vec::new(),
        }
    }

    /// No GitLab is configured.
    #[must_use]
    pub fn not_configured() -> Self {
        Self::empty(State::NotConfigured, None)
    }

    /// The settings or the token are wrong: `problem` says how.
    #[must_use]
    pub fn misconfigured(settings: Option<&Settings>, problem: impl Into<String>) -> Self {
        let mut health = Self::empty(State::Misconfigured, settings);
        health.problems.push(problem.into());
        health
    }
}

/// `GET /metadata`, the part the check reads.
#[derive(Debug, Deserialize)]
struct Metadata {
    version: String,
    revision: String,
    #[serde(default)]
    enterprise: bool,
}

/// The sentence for an edition that is not enterprise.
pub const NOT_ENTERPRISE: &str =
    "GitLab is no enterprise edition: GRD-03 needs GitLab Ultimate (custom fields, epics, custom status)";

/// Asks GitLab through `transport`, which carries the token of `settings`.
pub async fn check(settings: &Settings, transport: &impl Transport) -> Health {
    let mut health = Health::empty(State::Ok, Some(settings));
    let metadata: Metadata = match api::fetch(transport, &api::metadata()).await {
        Ok(metadata) => metadata,
        Err(failure) => return failing(health, &failure),
    };
    health.version = Some(metadata.version);
    health.revision = Some(metadata.revision);
    health.enterprise = Some(metadata.enterprise);
    let root: Result<serde_json::Value, Failure> = api::fetch(transport, &api::group(&settings.root_group)).await;
    if let Err(failure) = root {
        return failing(health, &failure);
    }
    if !metadata.enterprise {
        health.state = State::Degraded;
        health.problems.push(NOT_ENTERPRISE.to_owned());
    }
    health
}

fn failing(mut health: Health, failure: &Failure) -> Health {
    health.state = State::Failing;
    health.problems.push(failure.to_string());
    health
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorded::{Recorded, block_on};
    use serde_json::json;

    fn settings() -> Settings {
        Settings {
            url: "https://git.example.test".to_owned(),
            token_file: "/run/secrets/gitlab".to_owned(),
            root_group: "ulb/it".to_owned(),
        }
    }

    #[test]
    fn a_healthy_instance_reports_version_and_edition() {
        let health = block_on(check(&settings(), &Recorded::load("healthy")));
        assert_eq!(
            health,
            Health {
                state: State::Ok,
                url: Some("https://git.example.test".to_owned()),
                root_group: Some("ulb/it".to_owned()),
                version: Some("18.6.1-ee".to_owned()),
                revision: Some("6a1f0c2b9e3".to_owned()),
                enterprise: Some(true),
                problems: Vec::new(),
            }
        );
    }

    #[test]
    fn a_community_edition_is_degraded() {
        let health = block_on(check(&settings(), &Recorded::load("community")));
        assert_eq!(health.state, State::Degraded);
        assert_eq!(health.enterprise, Some(false));
        assert_eq!(health.problems, vec![NOT_ENTERPRISE.to_owned()]);
    }

    #[test]
    fn a_refused_token_fails() {
        let health = block_on(check(&settings(), &Recorded::load("unauthorized")));
        assert_eq!(health.state, State::Failing);
        assert_eq!(health.version, None);
        assert_eq!(health.problems, vec!["GitLab refused the token (401)".to_owned()]);
    }

    #[test]
    fn a_missing_root_group_fails() {
        let mut other = settings();
        other.root_group = "ulb/gone".to_owned();
        let health = block_on(check(&other, &Recorded::load("healthy")));
        assert_eq!(health.state, State::Failing);
        assert_eq!(
            health.version.as_deref(),
            Some("18.6.1-ee"),
            "the version is still shown"
        );
        assert_eq!(
            health.problems,
            vec!["GitLab knows no /groups/ulb%2Fgone, or the token does not see it".to_owned()]
        );
    }

    #[test]
    fn no_answer_fails() {
        let health = block_on(check(&settings(), &Recorded::new(Vec::<(String, _)>::new())));
        assert_eq!(health.state, State::Failing);
        assert!(health.problems[0].starts_with("GitLab cannot be reached"));
    }

    #[test]
    fn the_operator_sees_states_in_snake_case_and_never_the_token_file() {
        assert_eq!(
            serde_json::to_value(Health::not_configured()).unwrap(),
            json!({
                "state": "not_configured", "url": null, "root_group": null, "version": null,
                "revision": null, "enterprise": null, "problems": [],
            })
        );
        let wrong = Health::misconfigured(Some(&settings()), "bad token file");
        let shown = serde_json::to_value(&wrong).unwrap();
        assert_eq!(shown["state"], "misconfigured");
        assert_eq!(shown["problems"], json!(["bad token file"]));
        assert!(!shown.to_string().contains("/run/secrets"));
        assert_eq!(serde_json::to_value(State::Failing).unwrap(), json!("failing"));
        assert_eq!(serde_json::to_value(State::Degraded).unwrap(), json!("degraded"));
        assert_eq!(serde_json::to_value(State::Ok).unwrap(), json!("ok"));
    }
}
