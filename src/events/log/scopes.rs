//! Scopes of artifact types (#148, `okf/architecture/event-log.md`).
//!
//! A type whose artifacts can move between scopes (spaces, units,
//! classes) registers a [`ScopedType`] in its own file with
//! `inventory::submit!`. Its events then must name the scope the artifact
//! is in, and the history shows an event's values only to viewers of the
//! scope the artifact had when the event happened. A type without a
//! [`ScopedType`] has no scopes: its events name none.

use std::future::Future;
use std::pin::Pin;

/// What a scope resolver returns: the visible scope keys.
pub type ScopeFuture = Pin<Box<dyn Future<Output = laravel::Result<Vec<String>>> + Send>>;

/// One scope resolver call: who looks, at which scopes.
#[derive(Debug, Clone)]
pub struct ScopeLookup {
    /// The viewer's account.
    pub user_id: u64,
    /// Distinct scope keys, such as `space:12`, at most one page of events.
    pub scopes: Vec<String>,
}

/// An artifact type with scopes.
#[derive(Debug)]
pub struct ScopedType {
    /// Prefix of the type's IDs; an `ArtifactType` with it must exist.
    pub prefix: &'static str,
    /// Answers which of the scopes the viewer may see today, in any order;
    /// a scope that no longer exists or is hidden is left out. Only the
    /// events' own scopes are compared with the answer.
    pub visible: fn(ScopeLookup) -> ScopeFuture,
}

inventory::collect!(ScopedType);

/// The scope resolver of `prefix`, `None` for a type without scopes.
#[must_use]
pub fn of(prefix: &str) -> Option<&'static ScopedType> {
    inventory::iter::<ScopedType>
        .into_iter()
        .find(|kind| kind.prefix == prefix)
}

/// Problems of the registered scoped types: a prefix registered twice or
/// without an artifact type. Empty when all is well.
#[must_use]
pub fn problems() -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for kind in inventory::iter::<ScopedType> {
        if seen.contains(&kind.prefix) {
            problems.push(format!("scopes of `{}` are registered twice", kind.prefix));
        }
        seen.push(kind.prefix);
        if crate::references::type_of(kind.prefix).is_none() {
            problems.push(format!("scopes of `{}` have no artifact type", kind.prefix));
        }
    }
    problems
}
