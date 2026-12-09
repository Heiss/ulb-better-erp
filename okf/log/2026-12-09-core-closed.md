---
type: log-entry
date: 2026-12-09T22:30
kind: Code
issues: [5, 237]
---

Bundle core closed: okf/architecture/core.md maps the acceptance criteria of
#5 to tests and lists the abuse potential of the core with a test per risk.
New test `the_core_cannot_be_switched_off` (stored switch rows never block
the core). New check `cargo xtask abuse-tests` in CI: an "Abuse potential"
section has no placeholder left and names only tests that exist. Mass
actions over REST and MCP are open as #237.
