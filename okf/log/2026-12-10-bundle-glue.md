---
type: log-entry
date: 2026-12-10T06:10
kind: Decision
issues: [17, 29, 32, 37, 40]
---

First feature bundles: where their Laravel glue lives. [D] by Claude: a
bundle crate under `crates/bundles/<key>` cannot register commands,
because the registry and the `User` model live in the application crate,
which depends on the bundle crate. A bundle is therefore split like every
core part: framework-free logic in `crates/bundles/<key>`, glue in the
application module `crate::bundles::<key>`. No generated provider list is
needed. The wave-1 bundles (chat, files, gitlab-sync, mail-gateway,
workflows) are declared as stubs in `src/lib.rs`, so their slices touch
no central list. Pages: [repository layout](/ops/bundles.md),
[runtime self-registration](/architecture/patterns/runtime-self-registration.md),
[registry](/architecture/registry.md).
