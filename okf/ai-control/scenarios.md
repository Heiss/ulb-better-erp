---
type: Design
title: Scenarios - replayable flows of the web client
description: Format, runner and parallel runs of scenarios on the UI bridge (AIC-05); built in #191.
tags: [ai-control, scenarios, testing]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T07:40:00Z }
---

All entries **[D]** (Claude under the owner's delegation) until #191 lands
with its checks.

* A scenario is a JSON file in `e2e/scenarios/`: `persona`, `goal`,
  `optimal_steps`, `pages_needed` (R of lostness) and `steps`. A step is
  one of `press: <action id>`, `fill: {<field id>: <value>}`,
  `navigate: <path>`, `expect: {page, action: {id, enabled}, message}`.
  Only IDs of the [UI bridge](/ai-control/ui-bridge.md), never selectors.
* Runner: `npm run scenarios -- [--parallel N] [--repeat K] [filter]`; one
  browser context per run, each with its own seeded account, so runs do
  not share state. Output `runs/<id>/result.json` and the UX report.
* The MCP driver's journal (`runs/<run>/journal.jsonl`) converts into a
  scenario: a flow Claude explored once becomes a replayable check.
* JSON, not code: a scenario can be written, diffed and replayed by the
  agent and validated by a schema; logic stays in the runner.
