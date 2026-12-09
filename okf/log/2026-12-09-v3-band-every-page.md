---
type: log-entry
date: 2026-12-09T08:05
kind: Fix
issues: [122]
---

The V3 band shows on every page: the error page lacked it. Three checks keep
it so: a route walk (`tests/pages/mod.rs`, used by `tests/zones.rs` and
`tests/zones_v3.rs`: every HTML answer of every `GET` route is an Inertia
page that shares `zone`), a Vitest check that every page file uses the shell or
renders `<ZoneBand />`, and a Playwright run against the V3 build in the E2E
job, through the second factor with a TOTP code computed in the test.
