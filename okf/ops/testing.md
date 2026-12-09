---
type: Policy
title: Testing
description: Test kinds, when each runs, and the gates and floors, adapted from nova-imperium to Rust.
tags: [ops, testing, mutation, playwright, load]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
---

# Rules

* **[E]** Deterministic tests, mutation tests, Playwright e2e (owner,
  2026-12-08).
* **[V]** Tests first; they test behaviour, not markup. No test is skipped,
  weakened or deleted to get green.
* **[V]** No real clock or time zone in tests: a `Clock` port, a lint
  against `SystemTime::now`/`Utc::now` outside the adapter, the suite runs a
  second time with `TZ=Pacific/Kiritimati` and a date at the year boundary.
* **[V]** Time: Laravel for Rust has its own test clock (`laravel::now`,
  `app.travel`) and parallel test database copies (repository-setup thread,
  2026-12-08 [U] until checked in the framework docs); tests use those.
  SLA deadlines and cadences also need time travel in e2e: a controllable
  clock reachable from outside exists only behind the cargo feature
  `test-env`, which release builds never enable (as nova-imperium allows
  fast-forward only on demo and test instances, #654). Details in
  `okf/ai-control/`.
* **[V]** Randomness only through a seeded port (Monte Carlo forecast KAP-04
  is the main user).

# Kinds

| Kind | Proves | When |
|---|---|---|
| Unit | pure checks of commands, rules (WIP, SLA deadlines, forecast) | every PR (affected crates) |
| Repository | queries against a real PostgreSQL (testcontainers) | every PR (affected crates) |
| HTTP/MCP contract | every route and MCP tool against the real server | every PR |
| Property | forecast, capacity, merged-cell layout with `proptest`, fixed seed | every PR |
| Migration/upgrade | each migration on generated data; last release → HEAD | PR when migrations change; release PR |
| E2E (Playwright) | one spec per bundle, every visible acceptance criterion, desktop and phone, axe WCAG 2.1 AA | PR: smoke + touched bundles; release PR: all |
| Integration stack | GitLab, Stalwart, Nextcloud fakes or containers; mail through real SMTP to Stalwart | release PR; PR when compose changes |
| Mutation | `cargo-mutants` (Rust), Stryker (React/TypeScript client); floor per file: new 80 %, security-sensitive 90 %, cap 95 % | nightly on main and release PR: all, 12 shards; never on PRs (owner, 2026-12-08; [CI](/ops/ci.md)) |
| Client unit | Vitest for client logic (state, forms, board layout), not markup | every PR (touched pages) |
| Load | `goose`: 2,000 concurrent users on the production layout (DEP-08) [E]; 200 users as smoke on the 4-core/16 GB minimal setup (DEP-07) [D]; mixed read/chat/ticket/DocType list, 10-30 s think time [U], p95 targets [D] as budget | smoke and full on the release PR; on demand |
| Concurrency | parallel commands on the same board/ticket; no lost update (optimistic version check) | every PR (affected crates) |

# E2E isolation [D]

* **One session per worker.** The setup project creates one e2e account;
  each Playwright worker signs it in on its own (`e2e/tests/fixtures.ts`,
  worker fixture). A session shared by parallel workers lost flashed
  validation errors to the other worker's next page load: the form error
  never showed (`references.spec.ts`, PR 144; 1 failure in 20 local runs
  before, 0 in 50 after).
* Check: specs import `test` from `./fixtures`, never from
  `@playwright/test`; lint rule `no-restricted-imports` in `vite.config.ts`
  (CI job "Frontend", `vp check`). A guest spec opts out with
  `test.use({ storageState: { cookies: [], origins: [] } })`.
* **[D]** Exception: `e2e/tests/*.v3.ts` (V3 build, #122) import `test`
  from `@playwright/test`. They create their own account and pass the
  second factor in the test; the shared session of the N projects never
  passes it. Only the Playwright project `v3` (`ZONE=v3`) runs them, the N
  projects never match them.
* A repeat run of changed specs in CI was not added: the specs use fixed
  seeded data (one pair of units per project), so concurrent repeats of a
  spec collide with each other, not with the bug. [U] until specs create
  their own data.

# Gates

CI Gate as the one required check; line coverage 80 % per changed file and
a workspace floor on every PR, only rising ([CI](/ops/ci.md)); clippy complexity limits; `cargo-deny`; CodeQL;
gitleaks; Trivy. Details and ratchet files are owned by the repository-setup
thread.
