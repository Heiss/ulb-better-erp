---
type: log-entry
date: 2026-12-08T16:45
kind: Docs
issues: []
---

First concept for AI control of the web client in test environments:
product MCP, AI driver (`tools/ai-driver`) and test-env control kept
separate; deterministic evaluation per requirement ID; actor and load
levels with invariants; five layers against use on production; five open
points for the owner. Concept only, nothing built.

Update: web client decided as Laravel for Rust (beta, owner 2026-12-08);
concept adapted (Inertia + React client, in-process test harness with
time travel and seeders, `APP_ENV=testing` in the start guard).

Update: dynamic product MCP tools per DocType (doctype-engine bundle) and
organisation-unit scoped personas (ORG-01) added to driver tools,
evaluation and abuse review (A12).

Update: load target 2,000 concurrent users [E], latency budgets [V];
seed organisations generic (GEN-01).

Update: zones N and V3 (SEC-01..04): one zone per env and per LLM run,
cross-zone flows only as deterministic specs, abuse items A13-A15.
