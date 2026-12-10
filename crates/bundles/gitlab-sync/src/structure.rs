//! GitLab groups as the organisation (#18, GRD-10): the root group is the
//! department, its direct subgroups are the teams, and the projects below
//! a team belong to it. A team may order its projects in deeper subgroups;
//! they stay part of the team. Organisation units are linked to these
//! groups one to one: the department's unit to the root group, a unit
//! below it to a team group (`okf/architecture/gitlab-sync.md`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ulb_core::org::{OrgTree, UnitId};

use crate::api::{self, Failure, Transport};

/// A GitLab group, the fields the platform reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    /// GitLab's id.
    pub id: u64,
    /// Display name.
    pub name: String,
    /// Full path, such as `ulb/it/web`.
    pub full_path: String,
    /// The parent group's id; `None` for a top-level group.
    pub parent_id: Option<u64>,
    /// Link to the group in GitLab.
    pub web_url: String,
}

#[derive(Debug, Deserialize)]
struct Namespace {
    id: u64,
}

#[derive(Debug, Deserialize)]
struct RawProject {
    id: u64,
    name: String,
    path_with_namespace: String,
    web_url: String,
    namespace: Namespace,
}

/// A GitLab project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Project {
    /// GitLab's id.
    pub id: u64,
    /// Display name.
    pub name: String,
    /// Full path, such as `ulb/it/web/portal`.
    pub path_with_namespace: String,
    /// Link to the project in GitLab.
    pub web_url: String,
    /// Id of the group that holds it directly.
    pub group_id: u64,
}

impl From<RawProject> for Project {
    fn from(raw: RawProject) -> Self {
        Self {
            id: raw.id,
            name: raw.name,
            path_with_namespace: raw.path_with_namespace,
            web_url: raw.web_url,
            group_id: raw.namespace.id,
        }
    }
}

/// The department: the root group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Department {
    /// The root group.
    pub group: Group,
    /// The linked organisation unit.
    pub unit_id: Option<UnitId>,
    /// Projects directly in the root group, outside every team.
    pub projects: Vec<Project>,
}

/// A team: a direct subgroup of the root group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Team {
    /// The team's group.
    pub group: Group,
    /// The linked organisation unit.
    pub unit_id: Option<UnitId>,
    /// Full paths of the deeper groups of the team, sorted.
    pub subgroups: Vec<String>,
    /// The team's projects at any depth, sorted by path.
    pub projects: Vec<Project>,
}

/// Department -> teams -> projects, as GitLab shows it now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Structure {
    /// The root group.
    pub department: Department,
    /// The teams, sorted by path.
    pub teams: Vec<Team>,
    /// What does not fit the order, one sentence each.
    pub problems: Vec<String>,
}

/// The team a group belongs to: the ancestor whose parent is the root
/// group. `None` for a group outside the root group or in a cycle.
fn team_of(parents: &BTreeMap<u64, Option<u64>>, root: u64, mut id: u64) -> Option<u64> {
    // A chain longer than the number of groups is a cycle.
    for _ in 0..=parents.len() {
        match parents.get(&id) {
            Some(Some(parent)) if *parent == root => return Some(id),
            Some(Some(parent)) => id = *parent,
            _ => return None,
        }
    }
    None
}

/// The teams with their deeper groups, and the groups that fit nowhere.
fn teams(
    root: u64,
    descendants: Vec<Group>,
    problems: &mut Vec<String>,
) -> (BTreeMap<u64, Team>, BTreeMap<u64, Option<u64>>) {
    let parents: BTreeMap<u64, Option<u64>> = descendants.iter().map(|group| (group.id, group.parent_id)).collect();
    let (direct, nested): (Vec<Group>, Vec<Group>) =
        descendants.into_iter().partition(|group| group.parent_id == Some(root));
    let mut teams: BTreeMap<u64, Team> = direct
        .into_iter()
        .map(|group| {
            let team = Team {
                group,
                unit_id: None,
                subgroups: Vec::new(),
                projects: Vec::new(),
            };
            (team.group.id, team)
        })
        .collect();
    for group in nested {
        match team_of(&parents, root, group.id).and_then(|team| teams.get_mut(&team)) {
            Some(team) => team.subgroups.push(group.full_path),
            None => problems.push(format!("group {} is not below the root group", group.full_path)),
        }
    }
    (teams, parents)
}

/// Orders the root group, every group below it and every project below it.
#[must_use]
pub fn build(root: Group, descendants: Vec<Group>, projects: Vec<Project>) -> Structure {
    let mut problems = Vec::new();
    let (mut teams, parents) = teams(root.id, descendants, &mut problems);
    let mut department = Department {
        group: root,
        unit_id: None,
        projects: Vec::new(),
    };
    for project in projects {
        if project.group_id == department.group.id {
            problems.push(format!("project {} belongs to no team", project.path_with_namespace));
            department.projects.push(project);
            continue;
        }
        let team = team_of(&parents, department.group.id, project.group_id);
        match team.and_then(|team| teams.get_mut(&team)) {
            Some(team) => team.projects.push(project),
            None => problems.push(format!(
                "project {} is not below the root group",
                project.path_with_namespace
            )),
        }
    }
    let mut teams: Vec<Team> = teams.into_values().collect();
    teams.sort_by(|a, b| a.group.full_path.cmp(&b.group.full_path));
    for team in &mut teams {
        team.subgroups.sort();
        team.projects
            .sort_by(|a, b| a.path_with_namespace.cmp(&b.path_with_namespace));
    }
    department
        .projects
        .sort_by(|a, b| a.path_with_namespace.cmp(&b.path_with_namespace));
    Structure {
        department,
        teams,
        problems,
    }
}

/// Reads the structure below the root group `root_path` from GitLab.
///
/// # Errors
///
/// The first request that failed.
pub async fn fetch(transport: &impl Transport, root_path: &str) -> Result<Structure, Failure> {
    let root: Group = api::fetch(transport, &api::group(root_path)).await?;
    let descendants: Vec<Group> = api::fetch_all(transport, &api::descendant_groups(root.id)).await?;
    let projects: Vec<RawProject> = api::fetch_all(transport, &api::projects(root.id)).await?;
    Ok(build(
        root,
        descendants,
        projects.into_iter().map(Project::from).collect(),
    ))
}

/// A stored link: organisation unit `unit` is GitLab group `group`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    /// The organisation unit.
    pub unit: UnitId,
    /// The GitLab group's id.
    pub group: u64,
}

impl Structure {
    /// The structure with the stored links: each linked department or team
    /// names its unit; a link to a group GitLab no longer shows here
    /// becomes a problem.
    #[must_use]
    pub fn with_links(mut self, links: &[Link]) -> Self {
        for link in links {
            if link.group == self.department.group.id {
                self.department.unit_id = Some(link.unit);
            } else if let Some(team) = self.teams.iter_mut().find(|team| team.group.id == link.group) {
                team.unit_id = Some(link.unit);
            } else {
                self.problems.push(format!(
                    "organisation unit {} is linked to GitLab group {}, which is no longer the department or a team",
                    link.unit, link.group
                ));
            }
        }
        self
    }

    fn department_unit(&self, links: &[Link]) -> Option<UnitId> {
        links
            .iter()
            .find(|link| link.group == self.department.group.id)
            .map(|link| link.unit)
    }
}

/// Why a link cannot be made or removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// The organisation unit does not exist.
    UnknownUnit(UnitId),
    /// The group is neither the root group nor a team group.
    NotDepartmentOrTeam(u64),
    /// The unit is already linked.
    UnitLinked(UnitId),
    /// The group is already linked.
    GroupLinked(u64),
    /// A team is linked only after the department.
    DepartmentFirst,
    /// A team's unit must lie below the department's unit.
    OutsideDepartment(UnitId),
    /// The department is unlinked only after its teams.
    TeamsFirst,
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownUnit(unit) => write!(f, "no organisation unit {unit}"),
            Self::NotDepartmentOrTeam(group) => write!(
                f,
                "GitLab group {group} is neither the root group nor one of its direct subgroups"
            ),
            Self::UnitLinked(unit) => write!(f, "organisation unit {unit} is already linked"),
            Self::GroupLinked(group) => write!(f, "GitLab group {group} is already linked"),
            Self::DepartmentFirst => write!(f, "link the department to the root group first"),
            Self::OutsideDepartment(unit) => write!(f, "organisation unit {unit} is not below the department's unit"),
            Self::TeamsFirst => write!(f, "remove the links of the teams first"),
        }
    }
}

/// Whether `link` may be added to `links`: department -> team follows the
/// organisation tree (GRD-10).
///
/// # Errors
///
/// The rule it breaks.
pub fn check_link(tree: &OrgTree, links: &[Link], structure: &Structure, link: Link) -> Result<(), LinkError> {
    if !tree.contains(link.unit) {
        return Err(LinkError::UnknownUnit(link.unit));
    }
    let is_department = link.group == structure.department.group.id;
    if !is_department && !structure.teams.iter().any(|team| team.group.id == link.group) {
        return Err(LinkError::NotDepartmentOrTeam(link.group));
    }
    if links.iter().any(|stored| stored.unit == link.unit) {
        return Err(LinkError::UnitLinked(link.unit));
    }
    if links.iter().any(|stored| stored.group == link.group) {
        return Err(LinkError::GroupLinked(link.group));
    }
    if is_department {
        return Ok(());
    }
    let department = structure.department_unit(links).ok_or(LinkError::DepartmentFirst)?;
    if link.unit != department && tree.is_within(link.unit, department) {
        Ok(())
    } else {
        Err(LinkError::OutsideDepartment(link.unit))
    }
}

/// Whether the stored `link` may be removed from `links`; `department`
/// says whether it is the department's link.
///
/// # Errors
///
/// [`LinkError::TeamsFirst`] for the department's link while another link
/// is stored.
pub fn check_unlink(links: &[Link], link: Link, department: bool) -> Result<(), LinkError> {
    if department && links.iter().any(|stored| *stored != link) {
        Err(LinkError::TeamsFirst)
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[path = "structure_tests.rs"]
mod tests;
