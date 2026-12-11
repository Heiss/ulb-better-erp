//! The stored links between organisation units and GitLab groups (#18),
//! the work items and the pull's cursor (#19), merge requests,
//! environments and refresh times (#20). Model only: the rules are
//! in `ulb_bundle_gitlab_sync`, the information classes in `classes.rs`.

use laravel::model::model;
use laravel::time::Timestamp;

/// Organisation unit `org_unit_id` is the GitLab group `group_id`: the
/// department's unit the root group (`level` `department`), a unit below
/// it a team group (`level` `team`). One link per unit and per group.
#[model(table = "gitlab_group_links")]
pub struct GitLabGroupLink {
    pub id: u64,
    pub org_unit_id: u64,
    pub group_id: u64,
    pub group_path: String,
    pub level: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Work item `WI-<id>` (#19): the platform's read model of one GitLab
/// issue in a project of the team that `org_unit_id` is linked to. The
/// GitLab ids are empty while the outbox has not created the issue
/// (`sync_state` `pending`). Title and state as GitLab last showed them;
/// everything else is read in GitLab (`web_url`, ANF-09).
#[model(table = "work_items")]
pub struct WorkItem {
    pub id: u64,
    pub org_unit_id: u64,
    pub gitlab_project_id: u64,
    pub gitlab_issue_id: Option<u64>,
    pub gitlab_iid: Option<u64>,
    pub title: String,
    pub state: String,
    pub web_url: Option<String>,
    pub gitlab_updated_at: Option<String>,
    pub sync_state: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Where the next pull of the issues below root group `group_id` starts:
/// GitLab's `updated_at` of the latest change pulled so far.
#[model(table = "gitlab_pull_cursors")]
pub struct GitLabPullCursor {
    pub id: u64,
    pub group_id: u64,
    pub updated_after: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A merge request GitLab relates to the issue of work item
/// `work_item_id` (#20), with its latest pipeline; a copy for the view.
#[model(table = "gitlab_merge_requests")]
pub struct GitLabMergeRequest {
    pub id: u64,
    pub work_item_id: u64,
    pub project_id: u64,
    pub merge_request_id: u64,
    pub iid: u64,
    pub title: String,
    pub state: String,
    pub source_branch: String,
    pub web_url: String,
    pub pipeline_id: Option<u64>,
    pub pipeline_status: Option<String>,
    pub pipeline_web_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An environment of GitLab project `project_id` (#20), review apps
/// included; a copy for the view.
#[model(table = "gitlab_environments")]
pub struct GitLabEnvironment {
    pub id: u64,
    pub project_id: u64,
    pub environment_id: u64,
    pub name: String,
    pub state: String,
    pub tier: Option<String>,
    pub external_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// When `subject` (`item:<n>` or `project:<id>`) was last read from
/// GitLab (#20).
#[model(table = "gitlab_refreshes")]
pub struct GitLabRefresh {
    pub id: u64,
    pub subject: String,
    pub attempted_at: Timestamp,
    pub refreshed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
