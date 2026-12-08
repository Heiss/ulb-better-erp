---
type: log-entry
date: 2026-12-08T18:40
kind: Decision
issues: []
---

The owner decided (18:15 and 18:19 UTC) that pull requests, the merge queue
and main run no mutation tests, for fast iteration; the heavy tests run on
the release pull request, with the mutation setup of the reference project
ported to Rust. A line coverage gate per changed file and a floor ratchet
replace mutation on pull requests; the queue tool plans 4 packages for 4
builders (okf/ops/ci.md, okf/ops/queue.md).
