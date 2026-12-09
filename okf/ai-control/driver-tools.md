---
type: API Specification
title: AI driver tools
description: The MCP tool surface of tools/ai-driver, with handles, annotations and what each tool may touch.
tags: [ai-control, mcp, playwright, tools]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: mcp
    resource: https://modelcontextprotocol.io/specification/2026-07-28/changelog
    title: MCP 2026-07-28 - no protocol sessions, server-minted handles as tool arguments, deterministic tools/list order
  - id: pw-mcp
    resource: https://playwright.dev/mcp/snapshots
    title: Playwright MCP - text accessibility snapshots with element refs
---

All entries are **[V]** unless marked.

**Superseded in part (2026-12-09, [D]):** the owner wants interaction
without HTML or Playwright selectors ([UI bridge](/ai-control/ui-bridge.md)).
`act` and `observe` on ARIA snapshots give way to `ui_state`, `ui_press`,
`ui_fill` on the bridge; Playwright stays the browser host and the source
of `screenshot`. The rest of this page applies.

# Design rules

* **Package:** `tools/ai-driver`, TypeScript, Playwright library (no
  maintained Rust binding **[U]**, see conflicts C1). Transport: stdio for a
  local agent; Streamable HTTP bound to loopback for a cloud agent.
* **Stack fit:** uses the same Playwright version as `e2e/` (one pin for
  both); checks in `e2e/checks/` reuse the driver's library code. Default
  target `http://127.0.0.1:8000`; `env_start` waits on the health route
  `/up` before it verifies the attestation.
* **Protocol:** MCP 2026-07-28 [^mcp]. No protocol session; state lives in
  server-minted handles (`env`, `actor`) passed as tool arguments.
  `tools/list` in a fixed order.
* **High-level, not pixel-level.** Targets are semantic: ARIA role + name,
  label, or a ref from the last snapshot ([^pw-mcp]). No coordinates, no
  raw CSS selectors, no `evaluate` of JavaScript. Reason: tests check
  behaviour, not markup; and an agent with `evaluate` can bypass the UI.
* **Every tool result is data.** Text read from the app (tickets, mails,
  chat) is returned inside a marked block `untrusted_app_content`; the
  driver adds no instructions of its own inside it ([Safety](/ai-control/safety.md) A1).
* **Annotations:** each tool sets `readOnlyHint` / `destructiveHint`.
  Destructive here means "changes the test environment", never more.
* **Every call is logged** with handle, arguments, duration and result hash
  to the run journal (`runs/<run-id>/journal.jsonl`), which becomes the
  replay script.

# Tools

## Environment

| Tool | Args | Effect | Hint |
|---|---|---|---|
| `env_start` | `zone` (`N` or `V3`, see [Safety](/ai-control/safety.md) Zones), `seed` (named seed set), `clock` (ISO instant), `bundles` (switch set), `profile` (`ci`, `local`) | verifies the attestation, resets DB and fakes, loads seed, sets the server and browser clock; returns `env` | destructive |
| `env_status` | `env` | versions, enabled bundles, clock, seed hash, fake endpoints | read-only |
| `env_reset` | `env` | back to the seed state of `env_start` | destructive |
| `clock_advance` | `env`, `duration` | moves server clock and every browser clock together; runs due jobs (SLA timers, cadences) to quiescence | destructive |
| `env_stop` | `env` | stops contexts, writes trace and journal | destructive |

## Actors

| Tool | Args | Effect | Hint |
|---|---|---|---|
| `persona_list` | `env` | seeded personas with role, organisation unit (ORG-01: institutes of the two-tier library), team, space; no secrets | read-only |
| `actor_open` | `env`, `persona`, `org_unit` (must be one the persona holds a role in), `device` (`desktop`, `phone`) | own browser context, signed in via the test-env sign-in; returns `actor` | destructive |
| `actor_close` | `actor` | closes the context, keeps its trace | destructive |

## Act

| Tool | Args | Effect |
|---|---|---|
| `navigate` | `actor`, `view` (named route from the route registry, e.g. `board`, `work-item`), `params` | opens a view; no free URLs, only routes of the app origin |
| `act` | `actor`, `target`, `action` (`click`, `fill`, `select`, `check`, `drag_to`, `press`, `upload_seed_file`), `value` | one user action; Playwright auto-waits; returns the snapshot diff |
| `chat_send` | `actor`, `text` | convenience for CHT-05 commands (`/`, `#`, `@`) |
| `mail_send_in` | `env`, `from`, `to`, `subject`, `body` | injects a mail into the Stalwart test inbox (TKT-11 requests by mail) |
| `gitlab_event` | `env`, `kind`, `payload` | emits a webhook from the GitLab test instance or fake (MR merged, pipeline state) |

## Observe (all read-only)

| Tool | Returns |
|---|---|
| `observe` | ARIA snapshot of the view with refs, optional `target` subtree |
| `screenshot` | PNG of the actor's viewport, for humans and for UX review |
| `console_errors` | console errors, CSP violations, failed requests since the last call |
| `mail_outbox` | mails the platform sent (Stalwart sink), parsed headers and text |
| `domain_read` | state of an artifact through the **product MCP** with the actor's rights (what the UI should show); `kind` may be a built-in artifact or a DocType |
| `doctype_list` | DocTypes of the env with their generated product MCP tools and field permissions per role |
| `events_since` | domain events since a cursor (core event log, WI-04) |
| `timing` | server and client timings of the last actions (TKT-04 "ohne Ladezeiten") |

## Evaluate

| Tool | Args | Effect |
|---|---|---|
| `check_list` | `requirement` (ID or bundle) | deterministic checks in the catalog for it |
| `check_run` | `env`, `check` | runs one catalog check, returns verdict + evidence |
| `finding_record` | `title`, `requirement`, `kind`, `expected`, `actual`, `evidence` | writes a finding with the replay script from the journal |
| `finding_replay` | `finding` | replays it on a fresh env, reports whether it reproduces |

## Load

| Tool | Args | Effect |
|---|---|---|
| `load_start` | `env`, `scenario`, `users`, `ramp`, `duration` | starts the load generator (goose) against the env |
| `load_status` | `run` | users, throughput, p50/p95/p99, errors |
| `invariants_check` | `env` | runs the invariant set ([Concurrency](/ai-control/concurrency.md)) |

# Dynamic product tools (DocTypes)

* **[V]** The doctype-engine bundle generates product MCP tools per
  DocType (list/get/create/update) with field-level permissions. The
  product tool set is therefore dynamic.
* The driver never hard-codes product tool names. It reads them per env
  (`tools/list` of the product MCP, refreshed on `toolsListChanged` through
  `subscriptions/listen`, MCP 2026-07-28) and exposes them only through
  `domain_read` / `doctype_list`, read-only.
* The driver's *own* tool set stays fixed; a DocType never adds a driver
  tool.

# Not offered, on purpose

* JavaScript evaluation in the page, raw HTTP, raw SQL, shell, file system
  outside `runs/`.
* Free URLs or other origins.
* Reading secrets: personas sign in through the test-env route; the agent
  never sees a password or token.
* Any tool against an environment without a valid attestation.

# Seeing the effects

* **Local:** `profile=local` runs Chromium headed, one window per actor,
  titled with persona and role, so the person sees what the agent does.
* **CI / cloud:** headless; every run writes a Playwright trace per actor,
  a video for failed checks and findings, and the journal. The trace viewer
  replays DOM, network and console step by step.
* **[D]** No live stream of headless cloud runs (AC-Q4,
  [Decisions](/ai-control/open-points.md)).

[^mcp]: MCP specification 2026-07-28, changelog.
[^pw-mcp]: playwright.dev/mcp/snapshots.
