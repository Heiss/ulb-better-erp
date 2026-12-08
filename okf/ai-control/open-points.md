---
type: Decision Record
title: Decisions of AI control
description: AC-Q1 to AC-Q5 decided by Claude under the owner's delegation of 2026-12-08, with options, reason and the requirements they rest on.
tags: [ai-control, decisions, owner-delegation]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T16:55:00Z }
---

**Marker [D]:** decided by Claude under the owner's delegation of
2026-12-08 ("Auch entscheidest du die Fragen die offen sind"). Not an
owner decision [E]; the owner can overturn any of them. Chosen option
first, rejected options below it.

# AC-Q1 Test code in the server - [D] yes, only behind `test-env` (security)

1. **Chosen:** test-env control (seed, reset, clock, persona sign-in,
   quiescence cursor) behind cargo feature `test-env`, absent from release
   builds, guarded by the five layers of [Safety](/ai-control/safety.md).
2. Rejected: no test code, timestamps relative to the real clock. SLA
   (TKT-07), cadences (KAD-01..04) and forecasts (KAP-04) would need real
   waiting or test-only short SLAs; flaky at day boundaries; contradicts
   "deterministic tests" [E].
3. Rejected: clock and seed through a product admin API. It would exist in
   production: a backdoor.

Reason: the purpose of the nova-imperium rule is that production carries
no test code; L1 keeps that true for every release binary, while e2e gets
the deterministic time the requirements need. Laravel for Rust already
offers `travel`/`freeze_time` in-process; the `test-env` adapter only
extends that to the running e2e server.

# AC-Q2 AI clients of the driver - [D] Claude Code only

1. **Chosen:** Claude Code; the driver is a standard MCP server, so other
   clients stay possible without change.
2. Rejected for now: uniGPT. Its tool calling is unverified (GRD-14), and
   uniGPT is a product concern: it uses the product MCP with a person's
   rights, not the test driver.
3. Rejected: a public dev tool for any client. No requirement asks for it.

# AC-Q3 Where test environments run - [D] CI and developer machines (security)

1. **Chosen:** GitHub Actions per PR and nightly, plus developer
   machines; every env short-lived and created from seed.
2. Rejected: a shared long-lived instance at the institution. It invites
   real accounts and real data (conflicts C9, GEN-01: the institution is a
   configuration, seeds are invented), weakens L5 (network without egress)
   and is outside "only in a test environment" (S6) as a pure test tool.
3. Rejected: CI only. The owner wants to see the effects in the browser,
   which needs the local headed run.

# AC-Q4 Seeing the browser - [D] headed locally, trace and video in CI

1. **Chosen:** `profile=local` opens one headed window per actor; CI and
   cloud runs keep a Playwright trace per actor and video for failures and
   findings, attached to the run.
2. Rejected: live stream of headless cloud runs (noVNC). More moving parts
   and an exposed port per env, for a view the trace viewer gives after the
   run.
3. Rejected: trace viewer only. Too little for "see the effects" (S5).

# AC-Q5 Where findings go - [D] GitHub issues, sanitised (security)

1. **Chosen:** GitHub issue per reproduced finding, label `ai-finding`,
   containing check name, requirement ID, seed set and failing output
   only; traces stay CI artifacts with short retention, scanned by
   gitleaks.
2. Rejected: a private store with GitHub summaries. A second place to
   track work against the reference way of working (issues drive the loop).
3. Rejected: nightly report only. Findings would not enter the work queue.

Reason: the repository is public; seeds are invented (GEN-01), so a
sanitised issue carries no personal or institutional data.

# Settled elsewhere

* Laravel for Rust 0.2 (beta) is the full stack, server and Inertia +
  React client [E].
* Load target 2,000 concurrent users [E]; PostgreSQL [E]. Latency budgets
  are a [V] of the requirements analysis.
