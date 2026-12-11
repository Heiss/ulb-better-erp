//! Merge requests, pipelines and environments of a work item (#20, ANF-02,
//! WI-10): what the platform reads from GitLab to show how far a work item
//! has come, from merge request to environment. GitLab stays the store;
//! the platform keeps a copy for the view and links to GitLab for the rest.
//!
//! * The merge requests of a work item are the ones GitLab relates to its
//!   issue (they mention or close it), each with its latest pipeline.
//! * Environments are all of the issue's project; a review app belongs to
//!   the merge request whose source branch it was deployed from (GitLab's
//!   `review/<ref slug>` convention).
//! * GitLab's webhooks tell which project changed; [`Hook`] reads them.
//!   The token GitLab sends is compared in constant time.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::{Failure, Request, Transport, fetch, fetch_all};

/// The header GitLab sends the webhook's secret token in.
pub const TOKEN_HEADER: &str = "x-gitlab-token";

/// The header that names the kind of event.
pub const EVENT_HEADER: &str = "x-gitlab-event";

/// Most work items one merge request's text can name for a refresh: a
/// description listing more is refreshed by the polling fallback.
pub const MAX_MENTIONS: usize = 20;

/// A merge request as GitLab lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MergeRequest {
    /// GitLab's global id.
    pub id: u64,
    /// Number within its project.
    pub iid: u64,
    /// Its project (may differ from the issue's).
    pub project_id: u64,
    /// Title.
    pub title: String,
    /// `opened`, `closed`, `locked` or `merged`.
    pub state: String,
    /// Branch it merges from.
    pub source_branch: String,
    /// Link to it in GitLab.
    pub web_url: String,
}

/// A pipeline as GitLab lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Pipeline {
    /// GitLab's id.
    pub id: u64,
    /// Such as `running`, `success`, `failed`.
    pub status: String,
    /// Link to it in GitLab.
    pub web_url: String,
}

/// An environment of a project.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Environment {
    /// GitLab's id.
    pub id: u64,
    /// Such as `production` or `review/feature-x`.
    pub name: String,
    /// `available`, `stopping` or `stopped`.
    pub state: String,
    /// Such as `production`, `staging`, `development`.
    #[serde(default)]
    pub tier: Option<String>,
    /// Where it runs, if GitLab knows.
    #[serde(default)]
    pub external_url: Option<String>,
}

/// A merge request of a work item with its latest pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    /// The merge request.
    pub merge_request: MergeRequest,
    /// Its latest pipeline, if one ran.
    pub pipeline: Option<Pipeline>,
}

/// The merge requests GitLab relates to issue `iid` of `project` (a list).
#[must_use]
pub fn related_merge_requests(project: u64, iid: u64) -> Request {
    Request::new(format!("/projects/{project}/issues/{iid}/related_merge_requests"))
}

/// The latest pipeline of merge request `iid` of `project` (newest first,
/// one).
#[must_use]
pub fn latest_pipeline(project: u64, iid: u64) -> Request {
    Request {
        query: vec![("per_page", "1".to_owned())],
        ..Request::new(format!("/projects/{project}/merge_requests/{iid}/pipelines"))
    }
}

/// Every environment of `project` (a list).
#[must_use]
pub fn environments(project: u64) -> Request {
    Request::new(format!("/projects/{project}/environments"))
}

/// The merge requests of issue `iid` of `project` with their latest
/// pipelines, ordered by project and number. A pipeline GitLab does not
/// show (no right on the merge request's project, a failed call) is left
/// out; it does not cost the list.
///
/// # Errors
///
/// When the list itself cannot be read.
pub async fn merge_requests_of(transport: &impl Transport, project: u64, iid: u64) -> Result<Vec<Linked>, Failure> {
    let mut requests: Vec<MergeRequest> = fetch_all(transport, &related_merge_requests(project, iid)).await?;
    requests.sort_by_key(|request| (request.project_id, request.iid));
    let mut linked = Vec::with_capacity(requests.len());
    for merge_request in requests {
        let pipelines: Result<Vec<Pipeline>, Failure> =
            fetch(transport, &latest_pipeline(merge_request.project_id, merge_request.iid)).await;
        linked.push(Linked {
            pipeline: pipelines.ok().and_then(|found| found.into_iter().next()),
            merge_request,
        });
    }
    Ok(linked)
}

/// Every environment of `project`, ordered by name.
///
/// # Errors
///
/// When GitLab cannot be asked or refuses.
pub async fn environments_of(transport: &impl Transport, project: u64) -> Result<Vec<Environment>, Failure> {
    let mut found: Vec<Environment> = fetch_all(transport, &environments(project)).await?;
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// GitLab's `CI_COMMIT_REF_SLUG` of a branch: lower case, every character
/// but `a-z` and `0-9` replaced by `-`, at most 63 characters, no `-` at
/// either end.
#[must_use]
pub fn ref_slug(branch: &str) -> String {
    let replaced: String = branch
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '-'
            }
        })
        .take(63)
        .collect();
    replaced.trim_matches('-').to_owned()
}

/// The name of the review app of a merge request from `branch`.
#[must_use]
pub fn review_app_name(branch: &str) -> String {
    format!("review/{}", ref_slug(branch))
}

/// The issue numbers that a merge request's text names in its own project
/// (`#12`, also in `Closes #12`), in order, each once, at most
/// [`MAX_MENTIONS`]. References into other projects (`group/p#12`) and
/// to merge requests (`!12`) are not counted.
#[must_use]
pub fn mentioned_issues(text: &str) -> Vec<u64> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    for (at, _) in text.match_indices('#') {
        let before = at.checked_sub(1).map(|index| bytes[index]);
        if before.is_some_and(|byte| byte.is_ascii_alphanumeric() || b"/_-.&".contains(&byte)) {
            continue;
        }
        let digits: String = text[at + 1..].chars().take_while(char::is_ascii_digit).collect();
        let after = text[at + 1 + digits.len()..].chars().next();
        if digits.is_empty() || after.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        if let Ok(number) = digits.parse::<u64>()
            && number > 0
            && !found.contains(&number)
        {
            found.push(number);
            if found.len() == MAX_MENTIONS {
                break;
            }
        }
    }
    found
}

/// What a webhook of GitLab asks the platform to refresh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hook {
    /// A merge request changed: the work items it is linked to, and the
    /// issues its text names in its project.
    MergeRequest {
        /// Its project.
        project: u64,
        /// Its number.
        iid: u64,
        /// Issue numbers its title and description name.
        mentions: Vec<u64>,
    },
    /// A pipeline ran: the merge request it belongs to, and the
    /// environments its deployments may have changed.
    Pipeline {
        /// Its project.
        project: u64,
        /// The merge request it ran for, if any.
        merge_request: Option<u64>,
    },
    /// A deployment changed an environment of the project.
    Deployment {
        /// The project.
        project: u64,
    },
    /// An event the platform does not read; answered and dropped.
    Ignored,
}

fn number(value: &Value, pointer: &str) -> Option<u64> {
    value.pointer(pointer).and_then(Value::as_u64)
}

fn text(value: &Value, pointer: &str) -> String {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Reads a webhook: the event header and the JSON body. A body without the
/// fields the event needs is [`Hook::Ignored`].
#[must_use]
pub fn read_hook(event: &str, body: &Value) -> Hook {
    let project = number(body, "/project/id");
    match (event, project) {
        ("Merge Request Hook", Some(project)) => match number(body, "/object_attributes/iid") {
            Some(iid) => {
                let words = format!(
                    "{}\n{}",
                    text(body, "/object_attributes/title"),
                    text(body, "/object_attributes/description")
                );
                Hook::MergeRequest {
                    project,
                    iid,
                    mentions: mentioned_issues(&words),
                }
            }
            None => Hook::Ignored,
        },
        ("Pipeline Hook", Some(project)) => Hook::Pipeline {
            project,
            merge_request: number(body, "/merge_request/iid"),
        },
        ("Deployment Hook", Some(project)) => Hook::Deployment { project },
        _ => Hook::Ignored,
    }
}

/// Whether the token GitLab sent is the expected one, in time that does
/// not depend on where they differ.
#[must_use]
pub fn token_matches(expected: &str, given: &str) -> bool {
    let (expected, given) = (expected.as_bytes(), given.as_bytes());
    let mut difference = u8::from(expected.len() != given.len());
    for (index, byte) in expected.iter().enumerate() {
        difference |= byte ^ given.get(index).copied().unwrap_or(0);
    }
    difference == 0
}

#[cfg(test)]
#[path = "delivery_tests.rs"]
mod tests;
