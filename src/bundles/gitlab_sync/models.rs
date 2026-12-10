//! The stored links between organisation units and GitLab groups (#18).

use laravel::model::model;
use laravel::time::Timestamp;
use ulb_core::{Classified, InformationClass};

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

/// Which unit works in which GitLab group: the organisation chart and
/// GitLab's group names, intranet [D].
impl Classified for GitLabGroupLink {
    const CLASS: InformationClass = InformationClass::V2;
}
