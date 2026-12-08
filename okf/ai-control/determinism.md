---
type: Policy
title: Determinism of AI-driven runs
description: How clock, data, randomness, waits and the browser are fixed so that an AI run and its replay give the same result.
tags: [ai-control, determinism, flakiness, clock, seed]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: pw-clock
    resource: https://playwright.dev/docs/clock
    title: Playwright Clock API (install, setFixedTime, runFor, fastForward)
  - id: testing
    resource: /ops/testing.md
    title: Testing policy of this bundle (Clock port, seeded randomness)
---

All entries are **[V]** unless marked.

# What must be fixed

| Source of variance | Fix |
|---|---|
| Server time | all code reads time through `laravel::now()` (Laravel for Rust); a lint forbids `SystemTime::now`/`Utc::now` elsewhere ([^testing]). In-process tests use the framework's `travel`/`freeze_time`. For the running e2e server, a controlled adapter only in the `test-env` build; `env_start` sets T0, `clock_advance` moves it [U: hook point in the framework unverified] |
| Browser time | Playwright `page.clock.install({ time: T0 })` per context ([^pw-clock]); `clock_advance` moves server and every browser clock in one step |
| Time zone, locale | browser `Europe/Berlin`, `de-DE` (UX-06 German); server stores UTC; a second nightly run with `Pacific/Kiritimati` as in nova-imperium |
| Data | named seed sets as framework seeders; organisation tree, roles and personas are seed *data* with invented generic names, never names of a real institution (GEN-01 [E]: the ULB is one configuration, not code); at least one small and one large organisation seed; versioned in the repo; seed IDs fixed; seed hash returned by `env_status`; in-process tests use `refresh_database` (one database copy per test) |
| Randomness | seeded RNG port (Monte Carlo forecast KAP-04); seed per run in the journal |
| IDs | sequence-based IDs in test env, or UUIDv7 from the controlled clock + seeded RNG |
| External systems | GitLab, Stalwart, Nextcloud as containers or fakes started per env with fixed fixtures; no internet |
| Background jobs | `clock_advance` and every `act` wait until the job queue is empty (quiescence) before returning |
| Rendering | fixed viewport per device, `reducedMotion: reduce`, fonts bundled, no remote assets |
| Browser version | Playwright pinned; browser version in the journal |

# Waiting

* No sleeps. Playwright auto-waiting on locators.
* After an action the driver waits for **quiescence**: no pending request
  of the actor, SSE event cursor of the actor equals the server cursor, and
  the job queue is empty. The server exposes the cursor and queue depth only
  in the `test-env` build.
* A step that does not reach quiescence within a budget fails with the
  pending items named; it is a finding (TKT-04), not a retry.

# Flakiness rules

* **No retries in the gate.** A check that fails once is red.
* A check that passes and fails on the same commit is a bug of the check or
  of the app; it goes to the weekly flaky report and gets an issue, as in
  nova-imperium. It is never skipped to get green.
* Each new check runs 20 times on its PR (fixed seed, same commit) before
  it enters the catalog; any difference blocks.
* Isolation: one env per parallel worker (own database schema, own fake
  instances); checks never share an env.

# Where determinism ends

* **Explore mode:** the environment is deterministic, the agent is not.
  Therefore the journal, not the agent, is the record; replay uses the
  journal.
* **Load-watch:** interleaving of thousands of users is not reproducible.
  Invariants are checked instead of exact states; a violation is reduced to
  a deterministic two- or three-actor spec before it counts
  ([Concurrency](/ai-control/concurrency.md)).

[^pw-clock]: playwright.dev/docs/clock.
[^testing]: [Testing](/ops/testing.md).
