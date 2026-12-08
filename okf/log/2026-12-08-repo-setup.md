---
type: log-entry
date: 2026-12-08T17:30
kind: Decision and code
issues: []
---

Repository set up like nova-imperium (owner, 2026-12-08), on Laravel for
Rust 0.2.0 (owner, 2026-12-08): the skeleton at the root, framework-free
`crates/core`, bundles as Laravel packages under `crates/bundles/`, repository
checks in `crates/xtask`, Playwright smoke in `e2e/`, CI Gate, issue forms,
PR template, Renovate. The external font of the skeleton was removed so that
no page loads from a foreign host [V]; the smoke test enforces it.
