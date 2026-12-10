---
type: log-entry
date: 2026-12-10T02:40
kind: Decision and code
issues: [237]
---

Write commands have one limit per account, the same over REST and MCP
(core risk C11, spaces S10). [V] by Claude: `WRITE_LIMIT_PER_MINUTE`,
default 60 a minute, 1 to 10000, an invalid value stops the start;
counted in `registry::execute` before the space hook and the command, so
a refused call runs nothing; `429` with `Retry-After` over REST, the same
status in the MCP tool error. `GET` commands are not limited. Generic test
over every registered write command. Page:
[registry](/architecture/registry.md).
