---
type: log-entry
date: 2026-12-10T11:40
kind: Fix
---

The MCP driver no longer waits a fixed 5 s for the UI bridge. `actor_open`
checks the answer for `/login`, waits for `load` and then looks once: the
bridge is installed before `load`, so a missing bridge is a fact, and the
error names the HTTP status, console errors and failed requests the page
showed. The scenario test "parallel runs give the same verdicts as serial
runs" failed once in CI with "the app has no UI bridge" while the page had
not loaded. `e2e/tests/driver-readiness.spec.ts` forbids fixed timeouts,
sleeps, timers and cause-dropping `catch` in the whole e2e suite and covers
each way the page can fail ([UI bridge](/ai-control/ui-bridge.md), Readiness).
