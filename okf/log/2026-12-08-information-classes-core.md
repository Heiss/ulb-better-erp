---
type: log-entry
date: 2026-12-08T18:50
kind: Code
issues: [6]
---

Information classes V1 to V4 built in the core (#6): `InformationClass`,
`Zone`, `Classified`, `Definition` and the V4 flag `FlagState` with audit
events; `cargo xtask check-classes` in CI. Decided [D]: a field without a
class gets its entity's class but at least V2; the user who flags an
artifact does not see it either. Storage and UI of the flag follow.
