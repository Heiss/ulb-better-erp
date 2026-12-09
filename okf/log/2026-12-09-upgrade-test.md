---
type: log-entry
date: 2026-12-09T10:00
kind: Code
issues: [174]
---

CI job "Migrations (upgrade from the last release)" (MIG-05,
[Migrations](/ops/migrations.md)), part of the CI Gate: the newest CalVer
tag's binary migrates and seeds a database, this code's `migrate:safe`
upgrades it, a second run finds nothing, the seed runs again and the
server answers `/up`. Until the first release it only leaves a notice.
Tried locally with a temporary tag on `main`: a shared target directory
made cargo keep the release's binary for this code, and `grep -q` on the
output of `migrate:safe` ended it with SIGPIPE under `pipefail`; both are
avoided in the job (own target directory, output captured first).
