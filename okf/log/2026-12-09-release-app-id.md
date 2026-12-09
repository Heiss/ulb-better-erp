---
type: log-entry
date: 2026-12-09T16:30
kind: Owner input
issues: []
---

The owner gave the numeric ID of the release app (6120753). It replaces
`REPLACE_WITH_RELEASE_APP_ID` in `.github/rulesets/tags.json` and
`.github/rulesets/hotfix-create.json`; `cargo xtask rulesets` now checks
the files against that number when `RELEASE_APP_ID` is set. Next step for
the owner: import the `tags` and `hotfix-create` rulesets.
