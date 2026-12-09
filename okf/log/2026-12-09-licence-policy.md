---
type: log-entry
date: 2026-12-09T12:10
kind: Decision
issues: [183]
---

Licence policy [D] (decided by Claude under owner delegation): only
permissive licences are allowed for dependencies (`[licenses] allow` in
`deny.toml`), because the repository is public under MIT and the image ships
the binary. The CI checks crates with `cargo deny check licenses` and the npm
production dependencies with `cargo xtask npm-licenses` against the same
list. Copyleft only as an exception with its reason: today lightningcss
(MPL-2.0), the CSS compiler used unmodified at build time only.
