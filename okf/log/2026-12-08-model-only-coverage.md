---
type: log-entry
date: 2026-12-08T19:45
kind: Decision and code
issues: [7]
---

Coverage gate: files with nothing but `#[model]` structs are exempt after a
source check (`coverage::is_model_only`) instead of a manual floor-0 line;
for `coverage-floors.txt` `cargo xtask ratchet` counts a new floor below
80 % as a lowering (owner-review) and the removal of such a floor as a
raise; exceptions become pattern lines (`**/shell.rs`, command wrappers). Page:
[CI](/ops/ci.md).
