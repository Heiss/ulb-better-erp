---
type: Design
title: Scenarios - replayable flows of the web client
description: Format, runner, parallel runs and the scenario set (active and pending) on the UI bridge (AIC-05); issue #191.
tags: [ai-control, scenarios, testing, ux]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T08:20:00Z }
sources:
  - id: owner-0758
    resource: project chat, 2026-12-09 07:58 UTC (owner)
    title: "Die Szenarien sollten wesentliche Systeme und Anforderungen nutzen und klare Ziele verfolgen. Aber auch sprunghaft sein zwischen den Zielen, sodass man aus einer Ansicht schnell andere Informationen abrufen möchte."
---

Markers: **[E]** owner, **[D]** Claude under the owner's delegation,
**[U]** not enforced yet.

# Rules

* **[E]** Scenarios use the essential systems and requirements, follow
  clear goals and jump between goals: from one view quickly fetch other
  information ([owner-0758]). Check: `e2e/tests/scenarios.spec.ts`
  ("covers the core systems and jumps between goals": WI, TKT, KAP, CHT,
  ERP, AUT, BRD, UX present; at least three scenarios with two or more
  side goals).
* **[D]** A scenario is a JSON file `e2e/scenarios/<name>.json`, validated
  by `Scenario` in `e2e/driver/scenario.ts`: `goal`, `goals` (the jumps),
  `requirements` (OKF IDs), `status` (`active` / `pending` + `pendingOn`
  issues), `persona`, `zone`, `device`, `optimalSteps`, `pagesNeeded` (R
  of lostness) and `steps`. A step is `press`, `fill`, `navigate` or
  `expect` (`page`, `zone`, `signedIn`, `action` with `enabled`/`on`,
  `message`). Only UI IDs, never selectors; the last step is the goal
  state.
* **[D]** Pending scenarios are written now, before their features, and
  name the UI IDs the features must register. They are a contract: the
  bundle that builds `tickets.open:<id>` makes `ticket-to-work-items`
  runnable by switching it to `active`. A pending scenario is validated in
  CI and never run; personas other than `guest` and `staff` stay pending
  until seeded roles exist.
* **[D]** Values `{{email}}` and `{{password}}` stand for the run's own
  fresh account. **[U]** `{{totp}}` (second factor of zone V3) is used by
  a pending scenario; the runner supports it with the test-env sign-in of
  AC-Q1.
* **[D]** Every run has its own browser context and account; parallel runs
  give the same verdicts as serial runs (test "parallel runs give the same
  verdicts"). One browser per driver: parallel opens once launched a
  second browser that kept the runner alive (test checks `launches`).

# Run

`npm --prefix e2e run scenarios -- [--parallel N] [--repeat K] [filter]`
against a test-env build (`VITE_TEST_ENV=1 npm run build`, `cargo run`).
Output `e2e/runs/<run>/result.json` (per step: outcome, time, state after
it) and `journal.jsonl`. A driver journal becomes a scenario with
`-- --from-journal runs/<run>/journal.jsonl --name <name> --goal "<goal>"`.

# The set (2026-12-09)

| Scenario | Status | Systems | Jumps |
|---|---|---|---|
| sign-in, sign-in-wrong-password, sign-out, search, assigned, dark-mode | active | shell, sign-in | - |
| ticket-to-work-items | pending #49 #50 #51 #41 | mail, tickets, work items | ticket -> work item -> ticket |
| ticket-assignee-capacity | pending #50 #52 #60 #61 #58 | tickets, capacity (V3) | ticket -> person capacity in V3 -> ticket |
| board-wip-limit | pending #26 #22 #23 #61 | board, work items | board -> short info -> full page -> history |
| work-item-wiki-chat | pending #22 #35 #36 #30 #31 #32 | work items, wiki, files, chat | work item -> wiki -> file -> chat -> work item |
| team-capacity-commit | pending #60 #61 #62 #58 #16 | capacity, zones | N -> V3 with second factor |
| absence-to-capacity | pending #58 #60 | personnel, capacity (V3) | person -> team capacity -> person |
| room-for-cadence | pending #68 #104 #105 | facilities, calendar | rooms -> calendar |
| flow-release-and-undo | pending #82 #83 #84 | automation | flow -> runs |
| org-role-and-space | pending #163 | org units, roles, spaces | institute -> role -> space |
| morning-round | pending #22 #36 #49 | assigned, work items, tickets, wiki, search | five jumps, back to start |
| phone-ticket-glance | pending #49 #50 | tickets on a phone | - |
