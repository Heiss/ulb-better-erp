---
type: Open Points
title: Open points of AI control
description: Questions for the owner on AI control, each with options and the recommended one first; the build follows the recommendation until answered.
tags: [ai-control, open-points, owner]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
---

Recommended option first. Until the owner answers, the recommendation is
taken as **[V]**.

# AC-Q1 Test code in the server - blocks the build of part 3

nova-imperium [E there]: "Der Server bekommt keinen Testcode und keine
Testuhr." SLA deadlines (TKT-07), cadences (KAD) and forecasts (KAP-04)
need time travel; quiescence needs a cursor.

Laravel for Rust offers time travel in in-process tests; for the running
server it is unverified [U].

1. **Test-env control behind cargo feature `test-env`, absent from release
   builds, guarded by five layers ([Safety](/ai-control/safety.md)).**
2. No test code: seed data with timestamps relative to the real clock;
   SLA checks wait or use short test SLAs. Slower, flaky near midnight.
3. Clock and seed through the product's own admin API (would exist in
   production).

# AC-Q2 Which AI clients use the driver

1. **Claude Code only for now; MCP keeps it open for others.**
2. Claude Code and uniGPT (tool calling unverified, GRD-14).
3. Any MCP client, documented as a public dev tool.

# AC-Q3 Where test environments run

1. **CI (GitHub Actions) and developer machines; per PR a short-lived env.**
2. Plus one shared, long-lived test instance at the ULB for people to try.
3. Only CI.

# AC-Q4 Live view of the browser

"see the effects in the playwright browser" [E].

1. **Local: headed browser windows; CI/cloud: trace viewer and video after
   the run.**
2. Plus a live stream of headless cloud runs (noVNC or a screencast page).
3. Trace viewer only.

# AC-Q5 Where findings go

The repository is public.

1. **GitHub issues with label `ai-finding`, only check names and seed IDs.**
2. A private place (GitLab test instance or project files), summary only in
   GitHub.
3. Only the nightly report artifact, no issues.

# Also open elsewhere

* Decided 2026-12-08: Laravel for Rust (beta) with its Inertia + React
  client. The concept keeps the driver independent of framework internals
  ([Concept](/ai-control/concept.md), Framework).
* Decided 2026-12-08: 2,000 concurrent users [E]. Open: latency budgets
  (proposal p95 read < 300 ms, write < 1 s, chat < 1 s).
