---
type: Architecture
title: Tickets
description: Bundle tickets (issue 48, slice 49) - the platform's own ticket store, desks per space, requests from the portal, the team's queue, answers, rights, switch and abuse potential.
tags: [architecture, bundle, tickets, service-desk, spaces]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T06:40:00Z }
sources:
  - id: issue-48
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/48
    title: "Bundle tickets"
  - id: issue-49
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/49
    title: "tickets: Tickets from mail and portal"
---

# Requirements

| ID | Requirement | Where |
|---|---|---|
| TKT-01 | Own ticket store in the platform instead of OTRS (R3 [D]) | tables `ticket_desks`, `tickets`, `ticket_entries`; `src/bundles/tickets/` |
| TKT-02 | Tickets from mail and portal | portal: `/tickets`, `tickets.store`; mail: `open_ticket` with `Requester::Email`, wired to the mail-gateway when it exists (#41) |
| TKT-03 | The service team works only in the platform | queue `/tickets/spaces/{space_id}`, ticket page with answers |
| TKT-04 | No noticeable loading | indexed pages of 50 (`space_id, id`, `requester_id, id`); load scenario `crates/bundles/tickets/load.json`, p95 read < 300 ms (Q4) |

# Design [V]

Proposed by Claude on 2026-12-10, consistent with R1 (a space per team)
and the chat (#30); the owner can override any line.

* **Desk per space.** A team's space is its service desk. The desk has the
  name requesters see and is open or closed; no row means closed. Who holds
  `spaces.manage` for the team opens it (`tickets.desk.update`); requesters
  see only open desks of spaces where the bundle is on, by name, never the
  team or the space (`tickets.desks.list`).
* **Ticket.** Lies in one space; requester is an account (portal) or only
  a mail address (mail intake). Artifact ID `TK-<id>` (references), status
  `new` until #50 brings status and deadlines. First entry is the request.
* **Who sees a ticket.** Its requester (as requester, also when they are
  on the team), and everyone who sees its space (the team and units above
  it). Everyone else gets `404`, alike for an
  unknown ticket, on REST, MCP, the page and the badge.
* **Who writes.** Every signed-in account writes a request to an open desk.
  On a ticket, the requester answers as requester, everyone who sees the
  space as the team. Internal notes come with #50.
* **Persons (RCH-02).** The team sees the requester (they wrote to the
  desk). Team authors are named only to who sees the team's persons; the
  requester reads "Serviceteam".
* **Mail threading [V].** Outgoing mail carries `[TK-<id>]` in the subject
  (`rules::tagged_subject`); an incoming mail with a valid tag is an answer
  to that ticket, one without opens a new ticket (`rules::tagged_ticket`).
  The intake itself waits for the mail-gateway (#41).
* **Other parts open tickets** through `open_ticket` (the mail intake, the
  barrier feedback of #240), always into an open desk.
* **Dependencies.** `depends_on` is empty for this slice; work-items,
  mail-gateway and sla-workflows join with the slices that use them. The
  queue (`cargo xtask queue`) still lists #49 as blocked by them; the owner
  asked to build the base now (2026-12-10).

# Commands

| Command | Door | Space |
|---|---|---|
| `tickets.desks.list` | `GET /api/ticket-desks` | instance |
| `tickets.mine` | `GET /api/tickets` | instance |
| `tickets.list` | `GET /api/spaces/{space_id}/tickets` | path |
| `tickets.desk.update` | `PUT /api/spaces/{space_id}/tickets/desk` | path |
| `tickets.store` | `POST /api/ticket-desks/{desk_id}/tickets` | object (the desk's space; `404` for a closed or switched-off desk) |
| `tickets.show` | `GET /api/tickets/{ticket_id}` | object (the ticket's space) |
| `tickets.entries.store` | `POST /api/tickets/{ticket_id}/entries` | object |

# Abuse potential [V]

| # | Risk | Answer | Test |
|---|---|---|---|
| T1 | Reading a ticket of someone else | requester or sight of the space, else `404` like an unknown ticket | `nobody_else_sees_a_ticket` |
| T2 | Probing which spaces exist through desks | desks addressed by their own id; only open desks are listed, by name; a closed, switched-off or unknown desk answers alike `404` | `a_closed_desk_takes_no_requests`, `who_manages_the_space_opens_its_desk`, `the_switch_of_the_space_blocks_the_tickets` |
| T3 | Opening a desk without the right | `spaces.manage` for the team, `403`; who cannot see the space gets `404` | `who_manages_the_space_opens_its_desk` |
| T4 | REST and MCP differ | one command each, both doors tested | `rest_and_mcp_answer_alike` |
| T5 | Switch bypassed | registry switch per instance and space; pages, desk list, own requests; badges by `references::resolve` (#265) | `the_switch_of_the_space_blocks_the_tickets` |
| T6 | Flooding a desk (mass requests) | write limit per account on every write command (#237); 200 characters subject, 20,000 text | `empty_and_too_long_texts_are_refused` |
| T7 | The requester learns who works in the team (RCH-02) | team authors hidden without sight of the team's persons | `a_requester_writes_to_an_open_desk_and_the_team_answers` |
| T8 | A badge reveals a hidden ticket | resolver asks the same rule as the commands | `a_ticket_badge_is_shown_only_to_who_sees_the_ticket` |

* A requester's text may hold V3 data in a V2 space; the desk cannot
  detect it. The V4 flag (#116) does not cover tickets yet.
* Mail spoofing (a forged sender answering someone else's ticket) is a
  risk of the mail intake; it is answered with that slice.
