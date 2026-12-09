//! Owning units of artifact types (#207, RCH-02,
//! `okf/architecture/roles.md`).
//!
//! A type whose artifacts belong to one organisation unit registers an
//! [`OwnedType`] in its own file with `inventory::submit!`. The history
//! then names a person of an external source that no bundle linked to an
//! account ([`super::identities`]) only to viewers who see the persons of
//! that unit: the name of a GitLab user often identifies a member of the
//! owning team. A type without an [`OwnedType`], or an artifact without an
//! owning unit, names such persons only to holders of `org.people.view`
//! at the root, like an account without a unit.

use std::future::Future;
use std::pin::Pin;

/// What an owner resolver returns: the owning unit, if any.
pub type OwnerFuture = Pin<Box<dyn Future<Output = laravel::Result<Option<u64>>> + Send>>;

/// An artifact type whose artifacts belong to a unit.
#[derive(Debug)]
pub struct OwnedType {
    /// Prefix of the type's IDs; an `ArtifactType` with it must exist.
    pub prefix: &'static str,
    /// The unit that owns the artifact with this number today; `None`
    /// when it has none or does not exist.
    pub owner: fn(u64) -> OwnerFuture,
}

inventory::collect!(OwnedType);

/// The owner resolver of `prefix`, `None` for a type without owners.
#[must_use]
pub fn of(prefix: &str) -> Option<&'static OwnedType> {
    inventory::iter::<OwnedType>
        .into_iter()
        .find(|kind| kind.prefix == prefix)
}

/// Problems of the registered owned types: a prefix registered twice or
/// without an artifact type. Empty when all is well.
#[must_use]
pub fn problems() -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for kind in inventory::iter::<OwnedType> {
        if seen.contains(&kind.prefix) {
            problems.push(format!("owners of `{}` are registered twice", kind.prefix));
        }
        seen.push(kind.prefix);
        if crate::references::type_of(kind.prefix).is_none() {
            problems.push(format!("owners of `{}` have no artifact type", kind.prefix));
        }
    }
    problems
}
