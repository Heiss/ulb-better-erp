//! Bundle `gitlab-sync` (#17): the Laravel glue of `ulb_bundle_gitlab_sync`
//! (`okf/architecture/gitlab-sync.md`). Slice #18: the configured GitLab
//! instance with its health check for the operator, and the links between
//! organisation units and the GitLab groups of department and teams
//! (GRD-01, GRD-03, GRD-10). Every action is a registry command, so REST
//! and MCP reach it alike, under the bundle's switch.

mod classes;
mod commands;
mod console;
mod demo;
pub mod models;
pub mod settings;
pub mod transport;

use crate::registry::BundleEntry;
use crate::roles::PermissionEntry;

pub use ulb_bundle_gitlab_sync::KEY;

inventory::submit! {
    BundleEntry {
        key: KEY,
        depends_on: &[],
        description: "GitLab as the store of work items: connection, health, groups as organisation units",
    }
}

/// The key that lets an operator see the connection and link groups.
pub const MANAGE: &str = "gitlab_sync.manage";

inventory::submit! {
    PermissionEntry {
        key: MANAGE,
        root_only: true,
        description: "See the GitLab connection and link organisation units to GitLab groups (only on roles of the root unit).",
    }
}
