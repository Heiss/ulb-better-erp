---
type: log-entry
date: 2026-12-11T13:40
kind: Fix
issues: [304]
---

A run of the complete mutation run by hand lost four of 24 shards after more
than two hours ("hosted runner lost communication"). Cause: mutants that loop
while they allocate, such as `i += 1` -> `i *= 1` in `percent_decode`
(crates/loadtest), grow by about 40 MB a second until the cargo-mutants
timeout of about eight minutes, past the runner's 16 GB. Every test program of
a mutating job now runs with at most 4 GiB of address space (`prlimit`), so
such a mutant aborts within seconds and counts as caught; a workflow test
keeps every mutating job under that limit. Page: [CI](/ops/ci.md).
