---
type: log-entry
date: 2026-12-11T09:30
kind: Decision and code
issues: [40]
---

Bundle mail-gateway closed: both slices (#41 mail out and in, #42
calendar) are merged. A new generic test calls every command of the
bundle on both doors, so a later command cannot miss the REST and MCP
parity or the root-only key. The page maps each acceptance criterion of
#40 to its tests: [mail gateway](/architecture/mail-gateway.md).
