---
type: log-entry
date: 2026-12-08T19:20
kind: Decision and code
issues: []
---

Claude, under the owner's delegation and from the owner's instruction to
build in four parallel threads: the queue lets several slices of one bundle
be built at the same time when none waits for another, and allows 6 own
pull requests (4 builders plus infrastructure). Overlap is caught by the
merge-conflict check (okf/ops/queue.md).
