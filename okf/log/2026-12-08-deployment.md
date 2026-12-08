---
type: log-entry
date: 2026-12-08T17:25
kind: Decision
issues: []
---

The owner set the deployment requirements (17:13 UTC): slim Compose with env
and secrets files, SBOM and Trivy, scratch images with our CLI as default
command, one-command start, a demo instance. Added DEP-01 to DEP-06; the JS
sandbox moves from V8 to QuickJS so a static musl binary fits scratch.
