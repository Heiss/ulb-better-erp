use std::collections::{BTreeMap, BTreeSet};

/// Stable key of a feature bundle, e.g. `"tickets"`.
pub type BundleKey = &'static str;

/// The contract every feature bundle implements.
///
/// A bundle names its dependencies; the core decides the start order. A
/// bundle never imports another bundle's internals, only the core and the
/// public API of the bundles it declares.
pub trait Bundle: Send + Sync {
    /// Unique key, lower-case ASCII, at least 4 characters.
    fn key(&self) -> BundleKey;
    /// Keys of the bundles this bundle needs.
    fn depends_on(&self) -> &[BundleKey] {
        &[]
    }
}

/// Why a set of bundles cannot be started.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    /// Two bundles share one key.
    #[error("bundle key `{0}` is registered twice")]
    Duplicate(BundleKey),
    /// A key breaks the naming rule.
    #[error("bundle key `{0}` must be 4 to 32 characters of a-z, 0-9 or '-'")]
    InvalidKey(BundleKey),
    /// A bundle depends on a key that is not registered.
    #[error("bundle `{bundle}` depends on `{missing}`, which is not registered")]
    Missing {
        /// The bundle that declares the dependency.
        bundle: BundleKey,
        /// The key that is not registered.
        missing: BundleKey,
    },
    /// The dependencies form a cycle; the keys are the bundles on it.
    #[error("dependency cycle between bundles: {0:?}")]
    Cycle(Vec<BundleKey>),
}

fn key_is_valid(key: &str) -> bool {
    (4..=32).contains(&key.len())
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Orders the bundles so that every bundle comes after all of its
/// dependencies. The order is deterministic: among bundles that are ready at
/// the same time, the smaller key comes first.
///
/// # Errors
///
/// Returns a [`ResolveError`] for a duplicate or invalid key, a missing
/// dependency or a cycle.
pub fn resolve(bundles: &[&dyn Bundle]) -> Result<Vec<BundleKey>, ResolveError> {
    let graph = build_graph(bundles)?;
    let mut indegree: BTreeMap<BundleKey, usize> = graph.iter().map(|(key, deps)| (*key, deps.len())).collect();
    let mut ready: BTreeSet<BundleKey> = indegree
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(key, _)| *key)
        .collect();
    let mut order = Vec::with_capacity(graph.len());
    while let Some(next) = ready.pop_first() {
        order.push(next);
        for (key, deps) in &graph {
            if deps.contains(next) {
                let count = indegree.entry(key).or_default();
                *count -= 1;
                if *count == 0 {
                    ready.insert(key);
                }
            }
        }
    }
    if order.len() == graph.len() {
        Ok(order)
    } else {
        let cycle = indegree
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(key, _)| key)
            .collect();
        Err(ResolveError::Cycle(cycle))
    }
}

type Graph = BTreeMap<BundleKey, BTreeSet<BundleKey>>;

fn build_graph(bundles: &[&dyn Bundle]) -> Result<Graph, ResolveError> {
    let mut graph = Graph::new();
    for bundle in bundles {
        let key = bundle.key();
        if !key_is_valid(key) {
            return Err(ResolveError::InvalidKey(key));
        }
        let deps = bundle.depends_on().iter().copied().collect();
        if graph.insert(key, deps).is_some() {
            return Err(ResolveError::Duplicate(key));
        }
    }
    for (bundle, deps) in &graph {
        if let Some(missing) = deps.iter().find(|dep| !graph.contains_key(*dep)) {
            return Err(ResolveError::Missing { bundle, missing });
        }
    }
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(BundleKey, &'static [BundleKey]);

    impl Bundle for Fake {
        fn key(&self) -> BundleKey {
            self.0
        }
        fn depends_on(&self) -> &[BundleKey] {
            self.1
        }
    }

    fn run(bundles: &[Fake]) -> Result<Vec<BundleKey>, ResolveError> {
        let refs: Vec<&dyn Bundle> = bundles.iter().map(|b| b as &dyn Bundle).collect();
        resolve(&refs)
    }

    #[test]
    fn empty_set_resolves_to_empty_order() {
        assert_eq!(run(&[]), Ok(vec![]));
    }

    #[test]
    fn dependencies_come_first() {
        let order = run(&[
            Fake("wiki", &["core-auth"]),
            Fake("tickets", &["wiki", "core-auth"]),
            Fake("core-auth", &[]),
        ]);
        assert_eq!(order, Ok(vec!["core-auth", "wiki", "tickets"]));
    }

    #[test]
    fn independent_bundles_are_sorted_by_key() {
        let order = run(&[Fake("zeta", &[]), Fake("alpha", &[]), Fake("mike", &[])]);
        assert_eq!(order, Ok(vec!["alpha", "mike", "zeta"]));
    }

    #[test]
    fn diamond_releases_a_bundle_only_after_all_its_dependencies() {
        let order = run(&[
            Fake("base", &[]),
            Fake("left", &["base"]),
            Fake("right", &["base"]),
            Fake("aaaa", &["left", "right"]),
        ]);
        assert_eq!(order, Ok(vec!["base", "left", "right", "aaaa"]));
    }

    #[test]
    fn default_has_no_dependencies() {
        struct Plain;
        impl Bundle for Plain {
            fn key(&self) -> BundleKey {
                "plain"
            }
        }
        assert_eq!(Plain.depends_on(), [] as [&str; 0]);
        assert_eq!(resolve(&[&Plain]), Ok(vec!["plain"]));
    }

    #[test]
    fn duplicate_key_fails() {
        let result = run(&[Fake("wiki", &[]), Fake("wiki", &[])]);
        assert_eq!(result, Err(ResolveError::Duplicate("wiki")));
    }

    #[test]
    fn missing_dependency_fails() {
        let result = run(&[Fake("tickets", &["mail"])]);
        assert_eq!(
            result,
            Err(ResolveError::Missing {
                bundle: "tickets",
                missing: "mail"
            })
        );
    }

    #[test]
    fn cycle_fails_and_names_its_members() {
        let result = run(&[Fake("aaaa", &["bbbb"]), Fake("bbbb", &["aaaa"]), Fake("free", &[])]);
        assert_eq!(result, Err(ResolveError::Cycle(vec!["aaaa", "bbbb"])));
    }

    #[test]
    fn self_dependency_is_a_cycle() {
        let result = run(&[Fake("self", &["self"])]);
        assert_eq!(result, Err(ResolveError::Cycle(vec!["self"])));
    }

    #[test]
    fn key_rules() {
        assert!(key_is_valid("abcd"));
        assert!(key_is_valid("mail-ticket-2"));
        assert!(key_is_valid(&"a".repeat(32)));
        assert!(!key_is_valid("abc"));
        assert!(!key_is_valid(&"a".repeat(33)));
        assert!(!key_is_valid("Wiki"));
        assert!(!key_is_valid("wiki_x"));
        assert_eq!(run(&[Fake("abc", &[])]), Err(ResolveError::InvalidKey("abc")));
    }

    #[test]
    fn errors_have_readable_messages() {
        assert_eq!(
            ResolveError::Missing {
                bundle: "tickets",
                missing: "mail"
            }
            .to_string(),
            "bundle `tickets` depends on `mail`, which is not registered"
        );
        assert_eq!(
            ResolveError::Duplicate("wiki").to_string(),
            "bundle key `wiki` is registered twice"
        );
    }
}
