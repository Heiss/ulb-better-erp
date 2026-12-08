---
type: log-entry
date: 2026-12-08T19:45
kind: Decision and code
issues: [7]
---

Coverage gate: files with nothing but `#[model]` structs, and thin wrappers
(at most 30 code lines, no branch or loop), are exempt after a source check
(`coverage::is_model_only`, `coverage::is_thin_wrapper`) instead of manual
floor-0 lines;
for `coverage-floors.txt` `cargo xtask ratchet` counts a new floor below
80 % as a lowering (owner-review) and the removal of such a floor as a
raise. Page:
[CI](/ops/ci.md).
