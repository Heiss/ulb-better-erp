---
type: log-entry
date: 2026-12-09T08:05
kind: Fix
issues: [122]
---

The V3 band shows on every page: the error page lacked it. Three checks keep
it so: a route walk in `tests/zones.rs` / `tests/zones_v3.rs` (every page
route shares `zone`), a Vitest check that every page file uses the shell or
renders `<ZoneBand />`, and a Playwright run against the V3 build in the E2E
job, through the second factor with a TOTP code computed in the test.
