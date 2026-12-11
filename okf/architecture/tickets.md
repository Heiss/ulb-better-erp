---
type: Architecture
title: Tickets
description: Bundle tickets (issue 48, slices 49 and 50) - the platform's own ticket store, desks per space, requests from the portal, the team's queue, answers, text blocks, internal notes, deadlines, status, rights, switch and abuse potential.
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
  - id: issue-50
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/50
    title: "tickets: Text blocks, notes, deadlines and status"
---

# Requirements

| ID | Requirement | Where |
|---|---|---|
| TKT-01 | Own ticket store in the platform instead of OTRS (R3 [D]) | tables `ticket_desks`, `tickets`, `ticket_entries`; `src/bundles/tickets/` |
| TKT-02 | Tickets from mail and portal | portal: `/tickets`, `tickets.store`; mail: `open_ticket` with `Requester::Email`, wired to the mail-gateway when it exists (#41) |
| TKT-03 | The service team works only in the platform | queue `/tickets/spaces/{space_id}`, ticket page with answers |
| TKT-05 | Text blocks with placeholders, internal notes never to the requester, deadline from the SLA or by hand, status by hand (#50) | table `ticket_text_blocks`, columns `ticket_entries.internal`, `tickets.sla_due_at`, `tickets.manual_due_at`; `src/bundles/tickets/handling.rs`, `text_blocks.rs`; rules `crates/bundles/tickets/src/handling.rs`, `text_blocks.rs` |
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
* **Status by hand (#50) [V].** `new`, `open` (in Arbeit), `waiting`
  (wartet), `resolved` (gelöst), `closed` (geschlossen). Only the team sets
  it, in any order; nothing changes it on its own (an answer of the
  requester does not reopen a ticket). The requester reads it.
* **Deadline (#50) [V].** Two columns: `sla_due_at`, written by the SLA
  through `set_sla_deadline` (bundle sla-workflows, #47; until then
  nothing writes it), and `manual_due_at`, set by the team. The one set by
  hand wins; taking it away brings the SLA's back, and a later SLA run never
  overwrites it. A hand-set deadline lies between the ticket's arrival and
  366 days later. A ticket is overdue after its deadline while not
  `resolved` or `closed`. The deadline is the team's target: the requester
  does not read it (portal, own list, REST, MCP).
* **Internal notes (#50).** An entry with `internal = true`, written only
  by the team (`tickets.notes.store`). It is filtered out for the requester
  in `detail` by the rule `handling::reads_entry`, on every door; the mail
  out of a later slice must use the same rule, so a note is never sent.
* **Text blocks (#50) [V].** Per space, kept by who holds `spaces.manage`
  for its team (as the desk), read by everyone who sees the space, at most
  200 per space. Placeholders `{{ticket}}`, `{{subject}}`, `{{requester}}`
  (name, else mail address) and `{{desk}}`; an unknown or unclosed one is
  refused when saved. The writer's own name is no placeholder (RCH-02:
  team authors stay hidden from the requester unless they write it out).
  The team fills a block in for a ticket (`tickets.text_blocks.render`) and
  edits the text before sending it as answer or note. Page
  `/ticket-text-blocks/{space_id}`; the ticket page offers the blocks.
* **Feedback from workflows (#39) [V].** On a ticket that runs on a
  workflow, a transition's feedback text becomes the team's answer and a
  mail to the requester (`src/bundles/tickets/feedback.rs`, details on
  [workflows](/architecture/workflows.md)).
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
| `tickets.status.update` | `PUT /api/tickets/{ticket_id}/status` | object |
| `tickets.deadline.update` | `PUT /api/tickets/{ticket_id}/deadline` | object |
| `tickets.notes.store` | `POST /api/tickets/{ticket_id}/notes` | object |
| `tickets.text_blocks.list` | `GET /api/spaces/{space_id}/ticket-text-blocks` | path |
| `tickets.text_blocks.store` | `POST /api/spaces/{space_id}/ticket-text-blocks` | path |
| `tickets.text_blocks.update` | `PUT /api/spaces/{space_id}/ticket-text-blocks/{text_block_id}` | path |
| `tickets.text_blocks.destroy` | `DELETE /api/spaces/{space_id}/ticket-text-blocks/{text_block_id}` | path |
| `tickets.text_blocks.render` | `GET /api/tickets/{ticket_id}/text-blocks/{text_block_id}` | object |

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
| T9 | An internal note reaches the requester | filtered by one rule for page, REST and MCP; the requester cannot write one (`403`) | `internal_notes_never_reach_the_requester` |
| T10 | The requester changes status or deadline, or reads the team's deadline | team only (`403`), deadline removed from every requester view | `the_team_sets_the_status_by_hand`, `a_deadline_comes_from_the_sla_or_is_set_by_hand` |
| T11 | A text block leaks into another space or names a team member | a block is addressed through its space (`404` otherwise); no placeholder for the writer; `spaces.manage` to change | `text_blocks_are_kept_by_who_manages_the_space`, `text_blocks_are_filled_in_for_a_ticket` |
| T12 | Mass text blocks | at most 200 per space, plus the write limit (#237) | `text_blocks_are_kept_by_who_manages_the_space` |
| T13 | REST and MCP differ for the team's commands | both doors tested | `rest_and_mcp_answer_alike_for_handling` |

* A requester's text may hold V3 data in a V2 space; the desk cannot
  detect it. The V4 flag (#116) does not cover tickets yet.
* Mail spoofing (a forged sender answering someone else's ticket) is a
  risk of the mail intake; it is answered with that slice.
