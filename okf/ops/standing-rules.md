---
type: Policy
title: Standing rules
description: The owner's standing rules for every session - every problem becomes a deterministic test or CI check; build threads only from the queue. Read first.
tags: [process, rules, ci, tests, queue]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T19:35:00Z }
sources:
  - id: owner-1719
    resource: project chat, 2026-12-08 17:19 UTC
    title: "Du mergst bei grünem CI. Jeder Fehler, jede neue Erkenntnis oder neue Anforderungen gehen in einem Test oder deterministischen Tool in der CI auf."
  - id: owner-1927
    resource: project chat, 2026-12-08 19:27 UTC
    title: "Mache solch Verhalten zu deinem Standard. Wenn dir was auftritt, dann bau es als deterministischen Test ein. Da brauchst du mich nicht für."
---

# Rules

1. **[E]** Every error, new insight and new requirement ends in a test or a
   deterministic tool in the CI ([owner-1719]). Prose alone is not enough:
   the OKF page names the test or check that enforces it.
2. **[E]** When Claude notices a problem (a failure, a conflict, a gap, a
   rule that was bypassed), it builds the deterministic test or CI check on
   its own initiative, without asking the owner ([owner-1927]). Order: first
   the test or check that fails on the problem, then the fix, then the OKF
   page and a log entry. The owner is told afterwards.
3. **[E]** Claude merges on a green CI Gate ([owner-1719]).
4. **[D]** Build threads are started only from the output of
   `cargo xtask queue` ([queue](/ops/queue.md)), never by a manual
   exception. Reason: on 2026-12-08 four core slices were started by hand
   while central lists (`crates/core/src/lib.rs`, `src/routes/web.rs`)
   still had to be edited by every slice, and 14 of 21 pairs of open pull
   requests conflicted ([merge conflicts](/ops/merge-conflicts.md)). If the
   queue's answer looks wrong, its code and test change, not the start.
5. **[D]** A rule without a check is marked **[U]** on its page until the
   check exists.

# Checks that enforce these rules

| Rule | Check |
|---|---|
| 4, which work starts | `cargo xtask queue` and its tests ([queue](/ops/queue.md)) |
| No unused npm dependency or override | `cargo xtask npm-deps` |
| Conflicts between open pull requests | CI job "Merge conflicts", `cargo xtask conflicts` |
| A change of a central list stays alone | `cargo xtask central-lists` ([central lists](/architecture/patterns/central-lists.md)) |
| Every Rust file is mutated or excluded on purpose | `cargo xtask mutation-files` |
| No conflict markers committed | `cargo xtask conflict-markers` |
| Abuse sections are completed and name existing tests | `cargo xtask abuse-tests` ([core](/architecture/core.md)) |
| OKF indexes are generated, not hand-kept | `cargo xtask okf-index` ([OKF index](/ops/okf-index.md)) |
| 4, the start itself | **[U]** no check yet: a thread started outside the queue is not detected |
