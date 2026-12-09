---
type: log-entry
date: 2026-12-08T22:30
kind: Decision and code
issues: [112]
---

Release workflow as the release app [D]: release pull request from the
fragments on demand, tag, image on ghcr.io and GitHub release with SBOM and
Trivy report after its green push run. CalVer `YY.M.MICRO` from 1 as the
reference. Tag and hotfix rulesets as import files with a placeholder for the
app ID, which Claude cannot read; `cargo xtask rulesets` warns while it is there.
