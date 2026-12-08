---
type: Concept
title: AI control of the web client
description: How an AI agent drives the web client in a test environment, sees the effects in a Playwright browser and evaluates them against the requirements.
tags: [ai-control, mcp, playwright, testing, evaluation]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: owner-goal
    resource: project goal of 2026-12-08 (owner)
    title: "mcp interface and a package to use for AI so you can control easy the web client and see the effects in the playwright browser. It is only available in a testing environment."
  - id: req
    resource: Anforderungen_Stakeholder-Plattform.md (not committed, see conflicts C9)
    title: Requirements file, state 2026-12-08
  - id: scope
    resource: /requirements/scope-2026-12-08.md
    title: Scope of 2026-12-08 (S5, S6, S10)
  - id: mcp
    resource: https://modelcontextprotocol.io/specification/2026-07-28/changelog
    title: MCP specification 2026-07-28 (stateless, server-minted handles)
  - id: pw-mcp
    resource: https://playwright.dev/mcp/snapshots
    title: Playwright MCP accessibility snapshots and element refs
  - id: pw-clock
    resource: https://playwright.dev/docs/clock
    title: Playwright Clock API
---

Markers: **[E]** owner decided, **[V]** proposal, not confirmed, **[U]** unverified.
This page is a concept. Nothing here is built.

# Goal

* **[E]** An AI can control the web client and see the effects in a
  Playwright browser, only in a test environment ([^owner-goal]).
* **[E]** The AI uses the app itself, finds what works badly or does not
  match the requirements, and a parallel run checks for conflicts with
  thousands of concurrent users ([^scope] S10).
* **[V]** Purpose: the AI is an *explorer and reporter*. It never decides
  alone whether a requirement is met; deterministic checks decide
  ([Evaluation](/ai-control/evaluation.md)).

# Three separate parts

| # | Part | Where | Who uses it | Environments |
|---|---|---|---|---|
| 1 | **Product MCP** | core of the Rust server, tools registered by bundles | people and their AI (uniGPT, GRD-14 [E]) with *their own* rights | every environment, it is a product feature |
| 2 | **AI driver** (`tools/ai-driver`) | TypeScript package with its own MCP server on top of Playwright | Claude Code and other dev agents | test environments only |
| 3 | **Test-env control** | cargo feature `test-env` in the server: seed, reset, clock, persona sign-in | only the AI driver and the e2e suite | test environments only; absent from release builds |

* **[V]** Part 1 and part 2 are never merged. A product MCP tool that
  exists only for tests would be a backdoor in production; a driver tool
  that only exists in the product would make tests depend on rights.
* **[V]** The driver *uses* part 1 read-only as a second view on domain
  state (what the UI should show), next to the browser (what the UI shows).
* **[V]** Part 3 is the only server code that exists for tests. See
  [Safety](/ai-control/safety.md) for why it can never reach production and
  [Open points](/ai-control/open-points.md) AC-Q1 for the conflict with the
  nova-imperium rule "Der Server bekommt keinen Testcode".

# Flow of one evaluation run

```mermaid
sequenceDiagram
  participant A as AI agent (Claude Code)
  participant D as ai-driver MCP
  participant B as Playwright (Chromium contexts)
  participant S as Server (test-env build)
  participant X as Fakes: GitLab, Stalwart, Nextcloud
  A->>D: env_start(seed, clock)
  D->>S: verify attestation, reset, seed, set clock
  A->>D: actor_open(persona) x N
  D->>B: one browser context per actor
  A->>D: act(actor, target, action)
  B->>S: real HTTP/SSE as a person
  S->>X: real protocols (SMTP, GitLab API)
  A->>D: observe(actor) / mail_inbox / domain_read
  D-->>A: aria snapshot, events, mails, state
  A->>D: check(requirement-id)
  D-->>A: deterministic verdict + evidence
  A->>D: finding_record(...)
```

# Modes

| Mode | Driven by | Deterministic | Output | Gates CI |
|---|---|---|---|---|
| **Verify** | catalog of checks per requirement ID, no LLM | yes | pass/fail per check, trace | yes (as Playwright specs) |
| **Explore** | the AI agent, free | the environment is; the agent's choices are not | findings with replay script | no |
| **Load-watch** | load generator + AI agent observing one or more browsers | environment yes, interleaving no | invariant violations, latency, findings | nightly report; invariants gate |

* **[V]** A finding from Explore or Load-watch counts only after it is
  replayed as a deterministic Playwright spec that fails. This mirrors the
  nova-imperium rule that every review finding is first caught by a failing
  deterministic test.

# Quality of the driver itself

* **[V]** The driver is product-grade test infrastructure: unit tests
  (Vitest) and mutation tests (Stryker) with the same per-file floors as the
  rest of the repository; the safety tests of [Safety](/ai-control/safety.md)
  are on the sensitive-file list (floor 90 %).

# Pages

* [Driver tools](/ai-control/driver-tools.md) - the MCP tool surface of the AI driver
* [Determinism](/ai-control/determinism.md) - clock, seed, waits, flakiness
* [Evaluation](/ai-control/evaluation.md) - requirement IDs, checks, verdicts, findings
* [Concurrency and load](/ai-control/concurrency.md) - many actors, thousands of users, invariants
* [Safety](/ai-control/safety.md) - never production, abuse review
* [Open points](/ai-control/open-points.md) - what needs the owner

[^owner-goal]: Project goal of the owner, 2026-12-08.
[^scope]: [Scope of 2026-12-08](/requirements/scope-2026-12-08.md).
