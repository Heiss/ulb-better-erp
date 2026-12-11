//! Bundle `gitlab-sync` (#17, GRD-01, GRD-03, GRD-10): the framework-free
//! part of the platform's connection to the organisation's self-managed
//! GitLab (`okf/architecture/gitlab-sync.md`). The application's glue
//! (`app::bundles::gitlab_sync`) reads the settings, sends the requests this
//! crate describes and stores the links; this crate decides.
//!
//! * [`settings`]: the instance URL, the token file and the root group,
//!   checked; the token read from its file.
//! * [`api`]: the requests to GitLab's REST API v4, paging, and the
//!   [`api::Transport`] that sends them.
//! * [`health`]: what the operator sees about the connection.
//! * [`structure`]: GitLab groups as the organisation's structure,
//!   department -> team -> projects, and its links to organisation units.
//! * [`delivery`]: merge requests, pipelines and environments of a work
//!   item (#20), and what GitLab's webhooks ask to refresh.
//! * [`items`]: work items stored as GitLab issues (#19): the requests that
//!   create, change and pull them, and what a pulled issue means.

pub mod api;
pub mod delivery;
pub mod health;
pub mod items;
pub mod settings;
pub mod structure;

/// Replays recorded GitLab answers in the tests.
#[cfg(test)]
#[path = "recorded_tests.rs"]
mod recorded;

/// The bundle's key, as registered and switched.
pub const KEY: &str = "gitlab-sync";
