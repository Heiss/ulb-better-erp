---
type: log-entry
date: 2026-12-08T17:20
kind: Decision and code
issues: []
---

`cargo xtask queue`, a Rust port of the reference's `loop:queue`, decides
what is built next (owner, 2026-12-08). New against the reference [D]:
labels `bundle:<key>` and `wave:<n>`; an open issue of a dependency bundle
in the same or an earlier wave holds back its dependents; one pull request
per bundle at a time. See [Work queue](/ops/queue.md).
