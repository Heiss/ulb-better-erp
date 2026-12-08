//! Organisation units: the tree every other part hangs on (STR-02, ORG-01,
//! GRD-10, GRD-11; `okf/architecture/organisation.md`).
//!
//! The tree, the names of its levels and the flags of each level are data,
//! not code: a level is a [`Kind`] row, so the same code fits a two-tier
//! library, a company or a public authority (GEN-01). This module is pure:
//! the application loads the rows, builds an [`OrgTree`] and asks it.
//!
//! Visibility of data owned by a unit, [D] (open point Q12):
//!
//! 1. a unit sees everything below it (central editing from above);
//! 2. a unit sees the data of its own *domain*: the units that share the
//!    nearest isolated ancestor (an institute) or, without one, the root;
//! 3. a unit sees data that another unit released to it with a [`Share`].
//!
//! Everything else is invisible, so one institute never sees another's data
//! by default. Roles (#9) narrow this further; they never widen it.

use std::collections::{BTreeMap, BTreeSet};

/// Primary key of an organisation unit.
pub type UnitId = u64;

/// A level of the organisation, such as directorate, division, team or
/// institute. Levels are rows, not variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kind {
    /// Stable key, e.g. `"institute"`; same rule as a bundle key.
    pub key: String,
    /// Display name, e.g. `"Institut"`.
    pub label: String,
    /// Units of this kind are an isolation boundary: their subtree is a
    /// domain of its own (an institute with its own users).
    pub isolated: bool,
    /// Units of this kind may own a service (GRD-11: a service belongs to
    /// exactly one team).
    pub owns_services: bool,
}

/// One organisation unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// Primary key.
    pub id: UnitId,
    /// Parent unit; `None` only for the root.
    pub parent: Option<UnitId>,
    /// Key of its [`Kind`].
    pub kind: String,
}

/// An explicit release: the data of `from` and everything below it becomes
/// visible to `to` and everything below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    /// The releasing unit (owner of the data).
    pub from: UnitId,
    /// The unit that may now read it.
    pub to: UnitId,
}

/// Why a set of rows is not a valid organisation tree, or why a change
/// would break it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OrgError {
    /// A kind key breaks the naming rule.
    #[error("kind key `{0}` must be 4 to 32 characters of a-z, 0-9 or '-'")]
    InvalidKindKey(String),
    /// Two kinds share one key.
    #[error("kind `{0}` is defined twice")]
    DuplicateKind(String),
    /// Two units share one id.
    #[error("unit {0} is defined twice")]
    DuplicateUnit(UnitId),
    /// A unit names a kind that does not exist.
    #[error("unit {unit} has the unknown kind `{kind}`")]
    UnknownKind {
        /// The unit.
        unit: UnitId,
        /// The unknown kind key.
        kind: String,
    },
    /// A unit id that does not exist.
    #[error("unit {0} does not exist")]
    UnknownUnit(UnitId),
    /// More than one unit without a parent.
    #[error("the organisation has more than one root: {0:?}")]
    SeveralRoots(Vec<UnitId>),
    /// No unit without a parent, although there are units.
    #[error("the organisation has no root")]
    NoRoot,
    /// The parent links form a cycle; the ids are units on it.
    #[error("the parent links form a cycle through {0:?}")]
    Cycle(Vec<UnitId>),
    /// The root cannot be moved or deleted.
    #[error("the root unit cannot be moved")]
    RootIsFixed,
    /// A unit cannot move into its own subtree.
    #[error("unit {unit} cannot move below {parent}, which lies in its own subtree")]
    MoveIntoOwnSubtree {
        /// The unit to move.
        unit: UnitId,
        /// The new parent.
        parent: UnitId,
    },
    /// The unit's kind may not own services (GRD-11).
    #[error("unit {unit} of kind `{kind}` cannot own a service")]
    CannotOwnServices {
        /// The unit.
        unit: UnitId,
        /// Its kind.
        kind: String,
    },
}

/// Checks a kind key: 4 to 32 characters of `a-z`, `0-9` or `-`.
#[must_use]
pub fn kind_key_is_valid(key: &str) -> bool {
    (4..=32).contains(&key.len())
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// A validated organisation tree: one root, no cycles, known kinds.
#[derive(Debug, Clone)]
pub struct OrgTree {
    kinds: BTreeMap<String, Kind>,
    parents: BTreeMap<UnitId, Option<UnitId>>,
    unit_kinds: BTreeMap<UnitId, String>,
    shares: Vec<Share>,
}

impl OrgTree {
    /// Builds and validates the tree.
    ///
    /// # Errors
    ///
    /// Returns an [`OrgError`] for an invalid or duplicate kind, a duplicate
    /// unit, an unknown kind or parent, no or several roots, or a cycle.
    /// Shares that name an unknown unit are rejected as [`OrgError::UnknownUnit`].
    pub fn new(kinds: Vec<Kind>, units: Vec<Unit>, shares: Vec<Share>) -> Result<Self, OrgError> {
        let kinds = index_kinds(kinds)?;
        let mut parents = BTreeMap::new();
        let mut unit_kinds = BTreeMap::new();
        for unit in units {
            if !kinds.contains_key(&unit.kind) {
                return Err(OrgError::UnknownKind {
                    unit: unit.id,
                    kind: unit.kind,
                });
            }
            if parents.insert(unit.id, unit.parent).is_some() {
                return Err(OrgError::DuplicateUnit(unit.id));
            }
            unit_kinds.insert(unit.id, unit.kind);
        }
        let tree = Self {
            kinds,
            parents,
            unit_kinds,
            shares,
        };
        tree.check_links()?;
        Ok(tree)
    }

    fn check_links(&self) -> Result<(), OrgError> {
        for parent in self.parents.values().flatten() {
            self.require(*parent)?;
        }
        for share in &self.shares {
            self.require(share.from)?;
            self.require(share.to)?;
        }
        let roots: Vec<UnitId> = self
            .parents
            .iter()
            .filter(|(_, p)| p.is_none())
            .map(|(id, _)| *id)
            .collect();
        if roots.len() > 1 {
            return Err(OrgError::SeveralRoots(roots));
        }
        if roots.is_empty() && !self.parents.is_empty() {
            return Err(OrgError::NoRoot);
        }
        for id in self.parents.keys() {
            self.check_no_cycle_from(*id)?;
        }
        Ok(())
    }

    fn check_no_cycle_from(&self, start: UnitId) -> Result<(), OrgError> {
        let mut seen = BTreeSet::from([start]);
        let mut current = start;
        while let Some(parent) = self.parent(current) {
            if !seen.insert(parent) {
                return Err(OrgError::Cycle(seen.into_iter().collect()));
            }
            current = parent;
        }
        Ok(())
    }

    fn require(&self, id: UnitId) -> Result<(), OrgError> {
        if self.parents.contains_key(&id) {
            Ok(())
        } else {
            Err(OrgError::UnknownUnit(id))
        }
    }

    fn parent(&self, id: UnitId) -> Option<UnitId> {
        self.parents.get(&id).copied().flatten()
    }

    /// The root unit, if the tree has units.
    #[must_use]
    pub fn root(&self) -> Option<UnitId> {
        self.parents.iter().find(|(_, p)| p.is_none()).map(|(id, _)| *id)
    }

    /// Whether the unit exists.
    #[must_use]
    pub fn contains(&self, id: UnitId) -> bool {
        self.parents.contains_key(&id)
    }

    /// The kind of a unit.
    #[must_use]
    pub fn kind_of(&self, id: UnitId) -> Option<&Kind> {
        self.unit_kinds.get(&id).and_then(|key| self.kinds.get(key))
    }

    /// The unit and its ancestors, from the unit up to the root.
    #[must_use]
    pub fn path_to_root(&self, id: UnitId) -> Vec<UnitId> {
        if !self.contains(id) {
            return Vec::new();
        }
        let mut path = vec![id];
        let mut current = id;
        while let Some(parent) = self.parent(current) {
            path.push(parent);
            current = parent;
        }
        path
    }

    /// Whether `unit` is `ancestor` or lies below it.
    #[must_use]
    pub fn is_within(&self, unit: UnitId, ancestor: UnitId) -> bool {
        self.path_to_root(unit).contains(&ancestor)
    }

    /// The domain of a unit: its nearest isolated ancestor (itself
    /// included), or the root when there is none.
    #[must_use]
    pub fn domain(&self, id: UnitId) -> Option<UnitId> {
        let path = self.path_to_root(id);
        path.iter()
            .copied()
            .find(|unit| self.kind_of(*unit).is_some_and(|kind| kind.isolated))
            .or_else(|| path.last().copied())
    }

    /// Whether a member of one of `viewer_units` may read data owned by
    /// `owner` (rules 1 to 3 of the module documentation).
    #[must_use]
    pub fn can_see(&self, viewer_units: &[UnitId], owner: UnitId) -> bool {
        if !self.contains(owner) {
            return false;
        }
        viewer_units.iter().any(|viewer| {
            self.contains(*viewer)
                && (self.is_within(owner, *viewer)
                    || self.domain(owner) == self.domain(*viewer)
                    || self
                        .shares
                        .iter()
                        .any(|share| self.is_within(owner, share.from) && self.is_within(*viewer, share.to)))
        })
    }

    /// Whether a member of one of `viewer_units` may change `target`: the
    /// target lies in the subtree of one of the viewer's units. Central
    /// editing happens from above, decentral editing inside an institute
    /// (ORG-01). Roles (#9) add a role check on top.
    #[must_use]
    pub fn can_manage(&self, viewer_units: &[UnitId], target: UnitId) -> bool {
        self.contains(target) && viewer_units.iter().any(|viewer| self.is_within(target, *viewer))
    }

    /// Checks that `unit` may move below `new_parent`.
    ///
    /// # Errors
    ///
    /// Unknown units, moving the root, or moving into its own subtree.
    pub fn check_move(&self, unit: UnitId, new_parent: UnitId) -> Result<(), OrgError> {
        self.require(unit)?;
        self.require(new_parent)?;
        if self.parent(unit).is_none() {
            return Err(OrgError::RootIsFixed);
        }
        if self.is_within(new_parent, unit) {
            return Err(OrgError::MoveIntoOwnSubtree {
                unit,
                parent: new_parent,
            });
        }
        Ok(())
    }

    /// Checks that `unit` may own a service (GRD-11): it exists and its
    /// kind has `owns_services`. A service stores exactly one owner unit.
    ///
    /// # Errors
    ///
    /// [`OrgError::UnknownUnit`] or [`OrgError::CannotOwnServices`].
    pub fn check_service_owner(&self, unit: UnitId) -> Result<(), OrgError> {
        let kind = self.kind_of(unit).ok_or(OrgError::UnknownUnit(unit))?;
        if kind.owns_services {
            Ok(())
        } else {
            Err(OrgError::CannotOwnServices {
                unit,
                kind: kind.key.clone(),
            })
        }
    }
}

fn index_kinds(kinds: Vec<Kind>) -> Result<BTreeMap<String, Kind>, OrgError> {
    let mut index = BTreeMap::new();
    for kind in kinds {
        if !kind_key_is_valid(&kind.key) {
            return Err(OrgError::InvalidKindKey(kind.key));
        }
        let key = kind.key.clone();
        if index.insert(key.clone(), kind).is_some() {
            return Err(OrgError::DuplicateKind(key));
        }
    }
    Ok(index)
}

// Roles scoped to organisation units (#9); a submodule, so the hotspot
// `lib.rs` stays untouched.
#[path = "roles.rs"]
pub mod roles;

#[cfg(test)]
#[path = "org_tests.rs"]
mod tests;
