# Feature bundles

One crate per bundle: `crates/bundles/<key>/` with the package name
`ulb-bundle-<key>`. The workspace picks it up by glob, so adding a bundle
touches no shared file. See `okf/ops/bundles.md`.

No bundle exists yet. Which bundles exist and how they depend on each other
is decided in the requirements analysis (`okf/architecture/bundles.md`).
