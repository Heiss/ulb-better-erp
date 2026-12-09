---
type: Policy
title: Load test
description: ulb-load - how to run the load test against the demo or a production-like setup, scenario files per bundle, thresholds, the CI smoke, measured results.
tags: [ops, load, performance, testing, recurring]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T12:40:00Z }
sources:
  - id: owner-load
    resource: project chat, 2026-12-08
    title: "Owner: about 2,000 concurrent users in production (HA); minimal and demo setup on at most 16 GB RAM and 4 cores"
  - id: issue-184
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/184
    title: "delivery: load test for 2,000 concurrent users"
---

# Decisions

* **[E]** Target: about 2,000 concurrent users on the production setup
  (HA, [deployment](/ops/deployment.md) DEP-08); the minimal and demo
  setup runs on at most 16 GB RAM and 4 cores ([owner-load]).
* **[D]** Own tool `ulb-load` (`crates/loadtest`) instead of goose or k6:
  it reuses `reqwest`, `tokio` and `clap` already in `Cargo.lock` (no new
  crate, no second runtime), speaks the application's sign-in (session
  and `XSRF-TOKEN` cookies) and reads scenario files that every bundle
  brings itself. Decided by Claude under owner delegation, 2026-12-09.
* **[D]** Scenario files, no shared list
  ([runtime self-registration](/architecture/patterns/runtime-self-registration.md)):
  the core's steps in `crates/loadtest/scenarios/*.json`, a bundle's in
  `crates/bundles/<key>/load.json`. A bundle crate without `load.json`
  fails the test `every_bundle_crate_has_a_load_scenario`; a bundle
  without HTTP routes writes `{"area": "<key>", "reason": "..."}`.
  Board, wiki and work items do not exist yet (wave 1): their reads and
  writes come with their bundles through this test.
* **[D]** Model: closed loop. Each virtual user signs in once with its
  own account, runs the setup steps, then picks steps by weight with a
  pause of `--think` seconds ±50 % between them. Default think time
  **10 s**, the low (pessimistic) end of the assumption of 10 to 30 s per
  request in [deployment](/ops/deployment.md), so 2,000 users make about
  200 requests per second. Default ramp-up 300 s, measured 600 s.
* **[D]** Only requests that start after the ramp-up are measured. The
  two sign-in requests (`GET /login`, `POST /login`) have their own row
  `auth.login` and do not count into the total: bcrypt makes them slow on
  purpose.
* **[D]** Thresholds, the verdict of a run (exit code 1 when missed):
  error rate of the total at most **1 %**, p95 of the total at most
  **500 ms**, every virtual user signed in, at least one request. An
  error is an unexpected status, a timeout (30 s), a broken connection
  or a step whose variable no setup captured (`missing-variable`).
* **[D]** Deterministic where it can be: a fixed seed picks steps and
  pauses (`SplitMix64` per user), percentiles are nearest-rank over all
  samples, so the same samples give the same report. Latencies are
  measured and are not deterministic.
* **[D]** Accounts: `ulb load:accounts N --password-file F [--prefix
  load] [--team T]` creates `load-1@example.test` … with one shared
  bcrypt hash (2,000 accounts in about 4 s); with `--team` each account
  is a member with the role "Leitung" of that team, so it can write in
  the team's space. Only with `APP_ENV` local, testing or demo, like
  local sign-in.
* **[D]** Against a production setup: the same topology with `APP_ENV=demo`
  and `AUTH_LOCAL_ACCOUNTS=true` (a test environment, never real data);
  production refuses local accounts. **[U]** A run with API tokens (#89)
  instead of local accounts once tokens exist.
* **[D]** CI smoke, job "E2E (Playwright)", every pull request with code:
  20 users, 20 s, think time 0.2 s against the debug server of the job.
  Fails on any error or a sign-in that does not succeed; the p95 limit of
  5 s only catches a hang (a debug build on a shared runner gives no
  meaningful latency). The full run is the recurring task `load-test`
  every 30 days ([recurring](/ops/recurring.md)), not a gate.

# How to run

```
ulb db:seed organisation --force          # demo only; or an existing team
ulb space:create Lasttest --team "Team 1.1.2"
ulb load:accounts 2000 --team "Team 1.1.2" --password-file pw
ulb-load --base-url http://127.0.0.1:8000 --users 2000 --password-file pw \
  --json report.json --markdown report.md
```

The core scenario writes sections into the space named `Lasttest`
(capture `/[name=Lasttest]/id`). Every run adds sections; use a fresh
database for numbers that compare. Run `cargo run --release -p ulb-load`
from a checkout (`--root` names it); the scenario files are read at run
time.

# Results

Host for all runs below: one VM, 4 vCPUs (Xeon 2.1 GHz), 16 GB, server
(release build, native, `APP_DEBUG=false`), PostgreSQL 16 and the load
generator on the same host, main at `77ada43` plus this change. Not the
Compose limits and not the production layout. Core steps only (pages
home, assigned, search, space; API spaces, org units, registry; MCP
`tools/list`; writes: new section, 7 % of the steps).

| Run | Users | Think | Req/s | p50 ms | p95 ms | p99 ms | Errors | Sign-in p95 | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 2026-12-09 full3 | 2,000 | 10 s | 199 | 6.9 | 29.8 | 46.4 | 0 of 59,794 | 292 ms | passed |
| 2026-12-09 full2 (stress) | 2,000 | 3 s | 375 | 2,023 | 5,082 | 6,885 | 0 of 112,370 | 2.7 s | failed (p95) |

Findings:

* With the documented user model (10 s think time) one 4-core host
  carries 2,000 users with p95 30 ms; the slowest steps are the space
  page and `spaces.show` (p95 about 40 ms), which read all sections.
* The host saturates at about 375 to 480 requests per second (stress
  runs with 3 s think time, server at about 300 % CPU): above that,
  latency rises, errors stay 0. Headroom over the model: about 2x.
* Sign-in is CPU bound (bcrypt): 2,000 sign-ins within 120 s saturated
  the host (sign-in p95 27 s, 3 timeouts); within 300 s p95 0.3 s. Hence
  the default ramp-up of 300 s.
* Memory: server about 320 MB RSS, PostgreSQL about 470 MB, load
  generator up to 400 MB (it keeps every latency sample).
* Found and fixed while measuring: a setup request that timed out during
  the ramp-up made every later step of that user fail with
  `missing-variable`; the user now runs its setup again (test
  `timeouts_and_missing_variables_count_as_errors`).

# Open

* **[U]** A run on the production layout (two app replicas, PostgreSQL
  primary and standby) does not exist yet; that layout itself is open in
  [deployment](/ops/deployment.md).
* **[U]** A run inside the Compose limits (`compose.yaml`, app 1 GB).
