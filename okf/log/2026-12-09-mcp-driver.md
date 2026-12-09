---
type: log-entry
date: 2026-12-09T08:05
kind: Decision
issues: [189, 190]
---

Test-env UI bridge `window.__ulbUi` (state, press, fill) and the MCP
driver in `e2e/driver/` (server `ulb-ui` in `.mcp.json`) built. Claude
decided [D]: the driver lives next to the e2e tests (one Playwright pin)
instead of `tools/ai-driver`; it drives only loopback test-env builds;
the bridge is the attestation until the server-side `test-env` feature
exists. The spaces e2e test now survives a second run on one database.
