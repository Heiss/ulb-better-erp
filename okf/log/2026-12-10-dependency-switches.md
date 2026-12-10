---
type: log-entry
date: 2026-12-10T13:30
kind: Decision and code
issues: [268]
---

Production readiness review of 2026-12-10: bundle switches now follow
`depends_on`. A bundle is on only when every bundle it needs is on, for
the instance and the space; `ulb_core::registry::is_on` takes the
dependency lookup, `first_off` names the bundle that keeps another off,
and `registry::switches_of` is gone so no caller reads one bundle's rows
alone. Refusal, `GET /api/registry` (`off_by`) and `bundle:list` name the
dependency. Generic test over every pair of registered bundles in
tests/registry.rs with a fixture bundle `demo-dependent`. [V] following
the owner's message of 2026-12-10: a dependency is only what a bundle
cannot work without; tickets' links to work-items, mail-gateway and
sla-workflows are optional uses (okf/architecture/bundle-dependencies.md), to be
confirmed by the owner.
