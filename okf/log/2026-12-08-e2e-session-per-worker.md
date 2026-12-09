---
type: log-entry
date: 2026-12-08T22:30
kind: Code
issues: []
---

E2E: every Playwright worker signs in its own session (`e2e/tests/fixtures.ts`).
All workers shared one session, so a flashed form error could be consumed by
another worker's page load; `references.spec.ts` failed on PR 144 for that.
A lint rule keeps specs on the fixture. See [Testing](/ops/testing.md).
