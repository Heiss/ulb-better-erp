---
type: Design
title: Checks and metrics of the design system
description: Every deterministic check with the rules it enforces and where it runs; which rules each UX metric and scenario points to; how a breach refines the design.
tags: [ui, ux, checks, ci, metrics, scenarios]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T14:00:00Z }
sources:
  - id: metrics
    resource: /ai-control/ux-metrics.md
    title: Metric definitions and budgets (e2e/ux-budgets.json)
  - id: scenarios
    resource: /ai-control/scenarios.md
    title: Scenario set, active and pending
---

# Checks

| Check | Runs in | Rules |
|---|---|---|
| `resources/js/ui/design-rules.test.ts` | `npm test`, job Frontend | DS-COL-01..03, DS-THM-02 (static), DS-TXT-01, -03, -04, DS-LAY-02, DS-CMP-04, DS-FBK-03, DS-DOC-01 |
| `resources/js/ui/standards.test.ts` | `npm test`, job Frontend | DS-STD-01, DS-FRM-06, DS-MOT-02, DS-THM-03, DS-A11Y-07 |
| `resources/js/ui/raw-controls.test.ts` | `npm test` | DS-CMP-01 |
| `resources/js/ui/registry.test.ts` | `npm test` | DS-CMP-02, DS-FRM-03 |
| `resources/js/i18n/index.test.ts` + `tsc` | `npm test`, `npm run types:check` | DS-TXT-01 (keys), DS-TXT-02 |
| `resources/js/shell/*.test.ts` | `npm test` | DS-THM-01, DS-NAV-01, DS-CHT-01, DS-LAY-01, DS-V3-01 |
| `tests/shell.rs`, `tests/zones*.rs`, `tests/references.rs` | job Rust | DS-A11Y-05, DS-V3-01, DS-REF-01 |
| `e2e/tests/shell.spec.ts` (axe light + dark, geometry) | job E2E | DS-COL-04, DS-THM-01, DS-LAY-02/03, DS-NAV-01, DS-CHT-01/02, DS-A11Y-01/05/06 |
| `e2e/tests/{spaces,references,sign-in,zone-band}.spec.ts`, `zone-band.v3.ts` | job E2E | DS-A11Y-01, DS-REF-01/02, DS-NAV-02, DS-V3-01 |
| Scenarios + `e2e/ux-budgets.json` (PR 203) | job E2E, step "UX scenarios and budgets" | DS-FBK-02, metrics below |
| `e2e/tests/design-walk.spec.ts` page walk (#226): every GET page route of `route:list`, signed out and in, light and dark, desktop and phone | job E2E | DS-COL-04, DS-THM-02, DS-A11Y-01, DS-A11Y-04, DS-LAY-04 |
| `e2e/tests/keyboard-walk.spec.ts` keyboard and pointer walk (#227): every page, signed in and out, light and dark, desktop and phone | job E2E | DS-A11Y-02/03, DS-CMP-04 (Escape, focus return), DS-CMP-06 |
| `resources/js/ui/field-error.test.tsx`, `design-rules.test.ts` (alert only in `FieldError`), `e2e/tests/sign-in.spec.ts` (#228) | `npm test`, job E2E | DS-FRM-02 |
| `resources/js/build/web-size.ts` (#229) after `npm run build`, tests in `web-size.test.ts` | job Frontend, step "JavaScript and CSS size budget" | DS-PERF-01 |
| `e2e/tests/preferences-walk.spec.ts` preference walk (#239): forced colours, reduced motion, text spacing, orientation, dark colour scheme on every page | job E2E | DS-A11Y-07, DS-A11Y-08, DS-MOT-02, DS-THM-03 |

| ID | Rule | Check | Metrics | Scenarios |
|---|---|---|---|---|
| DS-PERF-01 | Entry JavaScript (entry chunk plus its static imports) and its CSS stay within the gzip budgets of `budgets.json` (`web_entry_js_gzip_bytes`, `web_css_gzip_bytes`; started 2026-12-10 at measured + 10 % [D]: 108,259 and 5,234 bytes); budgets only fall, a raise against the base fails | CI `web-size.ts` | LCP, INP | all |
| DS-DOC-01 | Every component file and exported control is named on [Components](/design/components.md) or on its own page under `okf/design/components/` (new components: own page, so no pull request edits the shared list) | CI `design-rules.test.ts` | - | - |

# From a metric to the rules

When a scenario breaks a budget, look first at these rules of the elements
the failing steps touched:

| Metric | Rules to look at |
|---|---|
| TS task success | DS-CMP-01..03, DS-FRM-*, DS-NAV-*, DS-BRD-02 |
| SE step efficiency, KLM | DS-NAV-01, DS-REF-02, DS-BRD-04, DS-FRM-04/05, DS-TBL-02, DS-CMP-05 |
| L lostness | DS-LAY-02, DS-NAV-*, DS-REF-02, DS-TXT-02 |
| DE dead ends, DWF | DS-CMP-02, DS-FBK-03, DS-EMP-01, DS-BRD-03, DS-TBL-03 |
| ERR errors | DS-FRM-02, DS-FBK-01/02, DS-TXT-05 |
| LCP, CLS | DS-PERF-01, DS-TYP-01, DS-LAY-01 |
| INP | DS-PERF-01, DS-CMP-06, DS-MOT-01 |
| AXE | DS-COL-*, DS-A11Y-*, DS-FRM-01, DS-STD-01 (which WCAG criterion) |
| P95 | DS-FBK-05 (and the server; okf/ops/testing.md load test) |

# Scenarios per area

Active today (PR 203): `sign-in`, `sign-in-wrong-password`, `sign-out`,
`search`, `assigned`, `dark-mode`. All others are pending on their
bundles and name the UI IDs those bundles must register ([scenarios]).

| Area | Scenarios |
|---|---|
| Tokens, theme | dark-mode, sign-in |
| Navigation, shell | search, assigned, morning-round, phone-ticket-glance |
| Forms, feedback | sign-in, sign-in-wrong-password, team-capacity-commit, flow-release-and-undo |
| Boards | board-wip-limit |
| References, short info | work-item-wiki-chat, morning-round, ticket-to-work-items |
| V3 band, zones | team-capacity-commit, ticket-assignee-capacity, absence-to-capacity |

# Refinement loop [D]

1. A scenario run breaks a budget or a rule; `--findings` files an
   `ai-finding` issue with a fingerprint ([metrics] AIC-07).
2. The fix names the DS rule it touches in the PR. If no rule covers the
   cause, the PR adds one here, with its check (standing rule: every
   problem becomes a deterministic check, okf/ops/standing-rules.md).
3. A rule whose check is "[U] review" and that caused a finding gets a
   check or an issue for one in the same PR.
4. Budgets only tighten (ratchet); loosening a budget or deleting a rule
   needs the owner.
