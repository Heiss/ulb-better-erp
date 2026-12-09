//! Roles defined at run time and assigned per organisation unit (#9,
//! RCH-01, RCH-02, ANF-04; `okf/architecture/roles.md`).
//!
//! A *permission* is a key that code defines and checks, such as
//! `org.members.manage`. A *role* is a row: a name, the unit that owns it
//! and a set of permission keys; people create, rename and delete roles at
//! run time. An *assignment* gives one user one role for one unit, the
//! *scope*: the permissions hold for the scope and everything below it.
//!
//! Roles narrow what the organisation tree lets a user see
//! ([`OrgTree::can_see`]); they never widen it. A permission therefore only
//! holds on a target the user can see, through an assignment whose scope
//! the user can see.
//!
//! Escalation rules [D]:
//!
//! 1. Nobody hands out what they do not hold: defining, changing, deleting,
//!    assigning or revoking a role needs every permission of that role, held
//!    at the place where it takes effect.
//! 2. A role is usable only in the subtree of its owner unit, so a role of
//!    an institute never takes effect outside it.
//! 3. Permissions marked `root_only` (for example new organisation levels)
//!    belong only to roles owned by the root.
//! 4. The organisation keeps at least one administrator: a user who holds
//!    [`ROLES_MANAGE`] and [`ROLES_ASSIGN`] at the root.
//!
//! This module is pure: the application loads the rows and asks it.

use std::collections::{BTreeMap, BTreeSet};

use super::{OrgTree, UnitId};

/// Create, rename, change and delete roles owned by a unit in the scope.
pub const ROLES_MANAGE: &str = "core.roles.manage";
/// Assign and revoke roles for units in the scope.
pub const ROLES_ASSIGN: &str = "core.roles.assign";
/// See the persons of units in the scope beyond the own units (RCH-02).
pub const PEOPLE_VIEW: &str = "org.people.view";

/// A permission as code declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission {
    /// Key, such as `org.members.manage`.
    pub key: &'static str,
    /// Only roles owned by the root may contain it.
    pub root_only: bool,
}

/// Checks a permission key: 3 to 64 characters of `a-z`, `0-9`, `_` and
/// `.`, with at least one `.`, not starting or ending with `.`.
#[must_use]
pub fn permission_key_is_valid(key: &str) -> bool {
    (3..=64).contains(&key.len())
        && key.contains('.')
        && !key.starts_with('.')
        && !key.ends_with('.')
        && !key.contains("..")
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'.')
}

/// Checks a role name: 1 to 100 characters after trimming, no control
/// characters.
#[must_use]
pub fn role_name_is_valid(name: &str) -> bool {
    let trimmed = name.trim();
    trimmed == name && (1..=100).contains(&trimmed.chars().count()) && !trimmed.chars().any(char::is_control)
}

/// Every permission the code declares, by key.
#[derive(Debug, Clone, Default)]
pub struct Catalogue {
    permissions: BTreeMap<&'static str, Permission>,
}

impl Catalogue {
    /// Builds the catalogue.
    ///
    /// # Errors
    ///
    /// [`RoleError::InvalidPermissionKey`] or
    /// [`RoleError::DuplicatePermission`]; the application refuses to start.
    pub fn new(permissions: impl IntoIterator<Item = Permission>) -> Result<Self, RoleError> {
        let mut index = BTreeMap::new();
        for permission in permissions {
            if !permission_key_is_valid(permission.key) {
                return Err(RoleError::InvalidPermissionKey(permission.key.to_owned()));
            }
            if index.insert(permission.key, permission).is_some() {
                return Err(RoleError::DuplicatePermission(permission.key.to_owned()));
            }
        }
        Ok(Self { permissions: index })
    }

    /// The permission with this key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Permission> {
        self.permissions.get(key)
    }

    /// Every permission, sorted by key.
    pub fn iter(&self) -> impl Iterator<Item = &Permission> {
        self.permissions.values()
    }

    /// Checks that a role owned by `owner` may contain `permissions`:
    /// every key is declared, root-only keys only on the root.
    ///
    /// # Errors
    ///
    /// [`RoleError::UnknownPermission`] or [`RoleError::RootOnly`].
    pub fn check_role(&self, tree: &OrgTree, owner: UnitId, permissions: &BTreeSet<String>) -> Result<(), RoleError> {
        for key in permissions {
            let permission = self.get(key).ok_or_else(|| RoleError::UnknownPermission(key.clone()))?;
            if permission.root_only && tree.root() != Some(owner) {
                return Err(RoleError::RootOnly(key.clone()));
            }
        }
        Ok(())
    }
}

/// One assignment as it takes effect: the permissions of the role for the
/// scope and everything below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    /// The unit the role was assigned for.
    pub scope: UnitId,
    /// The unit that owns the role.
    pub owner: UnitId,
    /// The role's permission keys.
    pub permissions: BTreeSet<String>,
}

/// Why a change to roles or assignments is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RoleError {
    /// A declared permission key breaks the naming rule.
    #[error("permission key `{0}` must be 3 to 64 characters of a-z, 0-9, '_' and '.', with at least one '.'")]
    InvalidPermissionKey(String),
    /// Two declarations share one key.
    #[error("permission `{0}` is declared twice")]
    DuplicatePermission(String),
    /// A role names a key no code declares.
    #[error("unknown permission `{0}`")]
    UnknownPermission(String),
    /// A root-only permission on a role not owned by the root.
    #[error("permission `{0}` is only allowed on roles of the root unit")]
    RootOnly(String),
    /// The user lacks a permission the action needs.
    #[error("missing permission `{0}`")]
    Forbidden(String),
    /// The user would hand out permissions they do not hold themselves.
    #[error("you cannot hand out permissions you do not hold here: {}", .0.join(", "))]
    Escalation(Vec<String>),
    /// The role belongs to another part of the organisation.
    #[error("role of unit {owner} cannot be assigned for unit {scope} outside its subtree")]
    OutsideOwner {
        /// Owner of the role.
        owner: UnitId,
        /// Requested scope.
        scope: UnitId,
    },
    /// The assignee cannot see the scope, so the role would never apply.
    #[error("the person cannot see unit {0}; add them to a unit there first")]
    AssigneeCannotSee(UnitId),
    /// The change would leave the organisation without an administrator.
    #[error("the organisation would have no administrator left (core.roles.manage and core.roles.assign at the root)")]
    LastAdministrator,
}

/// What one user may do: the units they belong to and their grants.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Actor {
    /// Units the user belongs to; they decide what the user sees.
    pub units: Vec<UnitId>,
    /// The user's assignments.
    pub grants: Vec<Grant>,
}

impl Actor {
    /// Whether the user holds `permission` on `target`: the target is
    /// visible to them, and one of their assignments contains it for a
    /// scope that covers the target, that they reach as a member (see
    /// [`reaches`]), and that lies in the subtree of the role's owner.
    #[must_use]
    pub fn holds(&self, tree: &OrgTree, permission: &str, target: UnitId) -> bool {
        tree.can_see(&self.units, target)
            && self.grants.iter().any(|grant| {
                grant.permissions.contains(permission)
                    && tree.is_within(target, grant.scope)
                    && tree.is_within(grant.scope, grant.owner)
                    && reaches(tree, &self.units, grant.scope)
            })
    }

    /// Requires `permission` on `target`.
    ///
    /// # Errors
    ///
    /// [`RoleError::Forbidden`].
    pub fn require(&self, tree: &OrgTree, permission: &str, target: UnitId) -> Result<(), RoleError> {
        if self.holds(tree, permission, target) {
            Ok(())
        } else {
            Err(RoleError::Forbidden(permission.to_owned()))
        }
    }

    /// Requires every key of `permissions` on `target` (rule 1).
    ///
    /// # Errors
    ///
    /// [`RoleError::Escalation`] with the missing keys, sorted.
    pub fn require_all<'a>(
        &self,
        tree: &OrgTree,
        permissions: impl IntoIterator<Item = &'a String>,
        target: UnitId,
    ) -> Result<(), RoleError> {
        let missing: Vec<String> = permissions
            .into_iter()
            .filter(|key| !self.holds(tree, key, target))
            .cloned()
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(RoleError::Escalation(missing))
        }
    }

    /// RCH-02: whether the user sees who works in `unit`. Persons of a
    /// unit are visible to its own members, to members of a unit it is
    /// released to (a share from the unit or a unit above it), and to
    /// holders of [`PEOPLE_VIEW`] for it; the level above sees none.
    #[must_use]
    pub fn sees_persons_of(&self, tree: &OrgTree, unit: UnitId) -> bool {
        self.units.contains(&unit)
            || tree.shares.iter().any(|share| {
                tree.is_within(unit, share.from) && self.units.iter().any(|own| tree.is_within(*own, share.to))
            })
            || self.holds(tree, PEOPLE_VIEW, unit)
    }

    /// RCH-02 for one person who belongs to `person_units`: visible when
    /// the user sees the persons of one of them. A person without a unit
    /// is visible only to holders of [`PEOPLE_VIEW`] at the root. Whether
    /// the user is that person is the caller's check.
    #[must_use]
    pub fn sees_person(&self, tree: &OrgTree, person_units: &[UnitId]) -> bool {
        if person_units.is_empty() {
            return tree.root().is_some_and(|root| self.holds(tree, PEOPLE_VIEW, root));
        }
        person_units.iter().any(|unit| self.sees_persons_of(tree, *unit))
    }

    /// Whether the user administers the whole organisation (rule 4).
    #[must_use]
    pub fn administers(&self, tree: &OrgTree) -> bool {
        tree.root()
            .is_some_and(|root| self.holds(tree, ROLES_MANAGE, root) && self.holds(tree, ROLES_ASSIGN, root))
    }

    /// Checks that the user may define a role owned by `owner` with
    /// `permissions`, or delete such a role.
    ///
    /// # Errors
    ///
    /// Unknown or root-only keys, a missing [`ROLES_MANAGE`], or
    /// permissions the user does not hold at `owner`.
    pub fn check_define(
        &self,
        tree: &OrgTree,
        catalogue: &Catalogue,
        owner: UnitId,
        permissions: &BTreeSet<String>,
    ) -> Result<(), RoleError> {
        catalogue.check_role(tree, owner, permissions)?;
        self.require(tree, ROLES_MANAGE, owner)?;
        self.require_all(tree, permissions, owner)
    }

    /// Checks a change of a role's permissions from `before` to `after`.
    /// The user needs every key of both sets, so they can neither add nor
    /// take away what they do not hold.
    ///
    /// # Errors
    ///
    /// As [`Actor::check_define`].
    pub fn check_change(
        &self,
        tree: &OrgTree,
        catalogue: &Catalogue,
        owner: UnitId,
        before: &BTreeSet<String>,
        after: &BTreeSet<String>,
    ) -> Result<(), RoleError> {
        let union: BTreeSet<String> = before.union(after).cloned().collect();
        catalogue.check_role(tree, owner, after)?;
        self.require(tree, ROLES_MANAGE, owner)?;
        self.require_all(tree, &union, owner)
    }

    /// Checks that the user may assign or revoke a role (owned by `owner`,
    /// with `permissions`) for `scope`: the scope lies below the owner
    /// (rule 2), the user holds [`ROLES_ASSIGN`] there and every key of
    /// the role (rule 1). Revoking needs the same, so a lower unit cannot
    /// strip a role that a higher one gave (rule 6).
    ///
    /// # Errors
    ///
    /// [`RoleError::OutsideOwner`], [`RoleError::Forbidden`] or
    /// [`RoleError::Escalation`].
    pub fn check_assignment_rights(
        &self,
        tree: &OrgTree,
        owner: UnitId,
        permissions: &BTreeSet<String>,
        scope: UnitId,
    ) -> Result<(), RoleError> {
        if !tree.is_within(scope, owner) {
            return Err(RoleError::OutsideOwner { owner, scope });
        }
        self.require(tree, ROLES_ASSIGN, scope)?;
        self.require_all(tree, permissions, scope)
    }
}

/// Whether a member of `units` reaches `unit` as a member, not only as a
/// reader of released data: the unit lies below one of their units or in
/// the same domain. A release ([`super::Share`]) lets another
/// institute read, never manage (rule 5).
#[must_use]
pub fn reaches(tree: &OrgTree, units: &[UnitId], unit: UnitId) -> bool {
    tree.contains(unit)
        && units
            .iter()
            .any(|own| tree.contains(*own) && (tree.is_within(unit, *own) || tree.domain(unit) == tree.domain(*own)))
}

/// Rule 5: a person gets a role only for a unit they reach as a member.
///
/// # Errors
///
/// [`RoleError::AssigneeCannotSee`].
pub fn check_assignee(tree: &OrgTree, scope: UnitId, assignee_units: &[UnitId]) -> Result<(), RoleError> {
    if reaches(tree, assignee_units, scope) {
        Ok(())
    } else {
        Err(RoleError::AssigneeCannotSee(scope))
    }
}

/// Rule 4: whether any of the actors (the state after a change)
/// administers the organisation.
///
/// # Errors
///
/// [`RoleError::LastAdministrator`] when none does.
pub fn check_administrator_left<'a>(
    tree: &OrgTree,
    actors: impl IntoIterator<Item = &'a Actor>,
) -> Result<(), RoleError> {
    if actors.into_iter().any(|actor| actor.administers(tree)) {
        Ok(())
    } else {
        Err(RoleError::LastAdministrator)
    }
}

#[cfg(test)]
#[path = "roles_tests.rs"]
mod tests;
