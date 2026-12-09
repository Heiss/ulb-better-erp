---
type: log-entry
date: 2026-12-09T07:20
kind: Decision and code
issues: [112]
---

The owner: the release app ID is no secret, Claude fills it in itself. The
session cannot read repository variables through its API access, so CI now
passes `vars.RELEASE_APP_ID` to `cargo xtask rulesets`: with the variable set,
the placeholder and any other app ID in a ruleset fail. The ID comes from that
CI run and replaces the placeholder in `tags.json` and `hotfix-create.json`.
