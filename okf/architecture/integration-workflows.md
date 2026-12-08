---
type: Architecture
title: Integration and document workflows
description: API, MCP, n8n node and webhooks for external control, and a Jira-like workflow engine for documents; how they fit the automations (AUT) and the V3 zone.
tags: [architecture, api, mcp, n8n, webhooks, workflow]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:10:00Z }
sources:
  - id: owner
    title: Message of the owner in this thread, 2026-12-08 17:03 UTC
  - id: n8n-starter
    resource: https://docsearch.algolia.com/mcp/docs/repo/n8n-io/n8n-nodes-starter
    title: n8n nodes starter (custom nodes as TypeScript npm packages)
---

# Requirements

Source of every **[E]**: [owner], 2026-12-08 17:03 UTC: "Die Plattform soll
sich leicht via API, MCP und n8n node ansteuern lassen und selbst eine
Workflow engine für Dokumente bereit stellen wie jira. Durch webhooks und
einer n8n Anbindung lassen sich auch komplexe Abläufe für externe Systeme
realisieren."

| ID | Requirement | Marker |
|---|---|---|
| INT-01 | Easy to control through an API. | [E] |
| INT-02 | Easy to control through MCP (also GRD-14). | [E] |
| INT-03 | Easy to control through an n8n node. | [E] |
| INT-04 | Webhooks, so that external systems can run complex flows (with n8n). | [E] |
| WF-01 | The platform provides its own workflow engine for documents, like Jira. | [E] |

# Design [D]

Decided by Claude under the owner's delegation (16:49 UTC); overridable.

* **One command layer, three doors.** Every action is a command of a bundle
  (patterns, point 4). The REST API (OpenAPI generated from the routes), the
  MCP tools and the n8n node all call the same commands with the rights of
  the calling account; no door has an action the others lack.
* **n8n node:** a TypeScript npm package `tools/n8n-node` built from the n8n
  node starter [^n8n]; it is generated from the OpenAPI description, plus a
  trigger node that receives the platform's webhooks. Tested against a
  local n8n in CI [V]. Licence of n8n itself (fair-code, not OSI) [U]; the
  node only talks to our API.
* **Webhooks:** subscriptions per event type and organisation unit, signed
  payloads (HMAC), retries with backoff through the outbox, a delivery log.
* **Workflow engine (WF-01):** a bundle `workflows`. A workflow is data:
  states, transitions, per transition the roles allowed, conditions,
  validators and post-functions, like Jira workflows. It attaches to any
  DocType and to typed documents (tickets, requirements, service drafts).
  Transitions are pure functions over the document and the actor, so they
  are deterministic and testable.
* **Relation to the automations (AUT-01..12):** post-functions are the
  hook: a post-function runs either a built-in action, a JavaScript flow in
  the sandbox (AUT-06, AUT-07) or sends a webhook (INT-04). Approved flows
  stay deterministic (AUT-05); n8n is the place for flows that reach
  external systems.
* **Existing bundles:** `sla-workflows` (TKT-06..08) and `approvals`
  (ANF-04..06) build on `workflows` instead of their own state machines.

# Red-team

| # | Risk | Answer |
|---|---|---|
| I1 | Webhooks and n8n send data out of the platform; V3 data must not leave the V3 zone (SEC-02) | Webhooks and the n8n node exist in zone N only; a payload carries only fields of class V1/V2; V3 zone webhooks only to targets inside the zone, off by default |
| I2 | n8n flows are not deterministic and not reviewed (against AUT-05, AUT-09) | n8n acts only through API accounts with their own roles; changes made by n8n are audited as that account; approved deterministic flows stay in the sandbox |
| I3 | Two engines for the same job (n8n vs AUT flows) | Rule: internal, approved, reversible steps in AUT flows; integration with external systems in n8n |
| I4 | A workflow edited by a user locks documents in a state with no way out | The editor refuses a workflow with unreachable states or no path to a final state (deterministic check) |
| I5 | Webhook storms under 2,000 users | Outbox with rate limits per subscription; the load test includes webhook delivery |
| I6 | Token leakage of API and n8n accounts | Scoped tokens per account and organisation unit, expiry, no V3 scope in zone N |

[^n8n]: n8n nodes starter.
