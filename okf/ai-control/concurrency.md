---
type: Policy
title: Concurrency and load
description: How several browser actors and thousands of simulated users run against one test environment, and which invariants must hold.
tags: [ai-control, concurrency, load, invariants, goose]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: scope
    resource: /requirements/scope-2026-12-08.md
    title: S10 thousands of concurrent users, parallel conflict thread
  - id: testing
    resource: /ops/testing.md
    title: Load with goose, 2,000 concurrent sessions [V, Q4]
---

All entries are **[V]** unless marked.

# Two levels

| Level | Tool | Users | Purpose | Visible in a browser |
|---|---|---|---|---|
| **Actors** | ai-driver, one Playwright context per persona | a few per env [U: limit to be measured on the CI runner] | conflicts people *see*: two people move the same card, edit the same work item, take the same ticket | yes, each actor |
| **Load** | goose (Rust) via `load_start`, HTTP + SSE like the browser | 2,000 concurrent users **[E]** (owner, 2026-12-08) | throughput, latency, lost updates, deadlocks, queue growth | through actors observing while load runs |

* **Load-watch mode:** load runs in the background, the AI keeps one or
  more actors in the browser and checks that the UI stays usable (TKT-04)
  and correct (live updates arrive, no stale view after reload).
* One scenario catalog for both: `scenarios/<bundle>/<name>.yaml` names
  the steps in the driver's vocabulary (`navigate`, `act`, `chat_send`,
  ...). The driver runs them in a browser, a generator turns them into
  goose transactions against the same HTTP routes. One source, no drift.
* Load uses only the public HTTP routes and the test-env sign-in; no direct
  DB writes, so load sees the same rules as people.

# Latency budgets

**[V]** proposal of the requirements analysis, not confirmed: p95 read
< 300 ms, p95 write < 1 s, chat delivery < 1 s, measured at 2,000
concurrent users. They become the `slow` threshold of the driver and the
nightly load gate once confirmed.

# Conflict scenarios (first set)

Derived from requirements; each also exists as a deterministic 2-actor
check with a forced interleaving (actor B acts between A's read and A's
write).

| Scenario | Requirements |
|---|---|
| Two people drag the same card to different columns | BRD-01, BRD-03 |
| Many people move cards into a column at its WIP limit | BRD-04, KAP-03 |
| Two people re-rank the same priority queue | BRD-02 |
| Two people edit the same work item description | WI-10 |
| Two service-team members take the same ticket; automatic distribution at the same time | TKT-09, TKT-10 |
| Mail reply to a ticket while an agent changes its status | TKT-05, TKT-11 |
| Approval given while the document changes | ANF-04, ANF-08 |
| Absence entered while a forecast is computed | KAP-01, KAP-02, KAP-04 |
| GitLab webhook and a platform edit on the same work item | GRD-01, GRD-07 |
| Chat burst in one room, thousands of readers | CHT-01, CHT-03 |

# Invariants (checked after every load run and every conflict check)

1. **No lost update:** every write carries the version it read; a stale
   version is rejected and shown to the person, never silently overwritten.
2. **WIP limits hold** at every committed state, not only in the UI.
3. **Ranks are a total order** per queue: no duplicates, no gaps that the
   UI cannot show.
4. **One owner per ticket assignment** at any time.
5. **Event log:** per artifact gapless sequence, append-only, every state
   change has exactly one event (WI-04).
6. **Outbox exactly-once as seen by the receiver:** every notification mail
   arrives once in the Stalwart sink (dedupe key per event).
7. **GitLab and read model converge** within a budget after load stops.
8. **No 5xx, no deadlock, job queue drains** within a budget after load stops.
9. **Rights hold under load:** a sample of negative checks (RCH-02) runs
   during load.

* A violated invariant is a finding. It counts only after it is reduced to
  a deterministic multi-actor check with a forced interleaving
  ([Evaluation](/ai-control/evaluation.md)).

# When it runs

* PR: the 2-actor conflict checks of touched bundles (deterministic).
* Nightly: full load at target size, Load-watch with the AI optional,
  invariants gate the nightly result.
* On demand: `load_start` from the agent.

[^scope]: [Scope of 2026-12-08](/requirements/scope-2026-12-08.md).
[^testing]: [Testing](/ops/testing.md).
