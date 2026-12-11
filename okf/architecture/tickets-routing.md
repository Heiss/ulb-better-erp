---
type: Architecture
title: Ticket distribution
description: Bundle tickets, slice 52 (TKT-10) - the team pulls, a person assigns themselves, the department head pushes to a team, a slot for AI suggestions; rights, concurrency, commands and abuse potential.
tags: [architecture, bundle, tickets, service-desk, distribution]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T09:40:00Z }
sources:
  - id: issue-52
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/52
    title: "tickets: Distribution: pull, push and self-assignment"
---

# Requirements

| ID | Requirement | Where |
|---|---|---|
| TKT-10 | The team pulls, the department head pushes to teams, people assign themselves | `tickets.pull`, `tickets.route`, `tickets.assign`, `tickets.release`; `ulb_bundle_tickets::routing`, `src/bundles/tickets/routing.rs` |
| TKT-10 | A slot for AI suggestions, filled by ai-agent | `RoutingSuggester` (inventory), shown by `tickets.routing.show` |

Base of the bundle: [tickets](/architecture/tickets.md).

# Design [V]

Proposed by Claude on 2026-12-10, consistent with R1 (a space per team)
and the roles of #9; the owner can override any line.

* **Holder.** A ticket has at most one holder, a person
  (`ticket_assignments`, unique per ticket). The ticket stays in its space
  either way; the holder is who works on it.
* **Pull (the team).** A member of the space's team pulls the oldest free
  ticket with status `new` of the queue; it is assigned to them at once.
  Two pulls at the same time take two tickets (`FOR UPDATE SKIP LOCKED`
  and the unique holder). Status filter widens when #50 brings statuses.
* **Self-assignment (a person).** A member of the space's team takes a
  given free ticket; a ticket someone else holds answers `409` (no take
  over, one owner per ticket, invariant 4 of
  [concurrency](/ai-control/concurrency.md)). The holder gives it back;
  who may route gives back anyone's.
* **Own requests.** A team member who asks their own desk stays the
  requester of that ticket (#49): they do not pull, take or route it, and
  `tickets.pull` skips it; a colleague does.
* **Member** means a member of the space's team unit itself. Who sees the
  space from above (department, directorate) reads the ticket but does not
  pull or take it.
* **Push (the department head).** New permission key `tickets.route`
  (not root-only, so the role "Leitung" holds it). Pushing moves the
  ticket to another team's space; the caller holds `tickets.route` for
  both teams (in practice for the department above them), sees the target
  and the bundle is on there. The assignment ends with the push; the new
  team pulls or takes it. A push that finds the ticket moved meanwhile
  answers `409` (no lost update).
* **Requester.** Sees the ticket as before, now with the new desk's name;
  never the distribution (`404` on every routing command).
* **Suggestions (slot).** Another bundle registers
  `inventory::submit!(RoutingSuggester { name, suggest })` in its own file
  (ai-agent, #15 of the build order). `tickets.routing.show` asks every
  suggester and keeps only suggestions the reader could act on: a space
  among the reader's push targets (or the ticket's own), a person among
  the team's members the reader may see (RCH-02); at most 5, reasons cut
  to 200 characters. A failing suggester is skipped. Suggestions are only
  shown; a person applies one with a push or an assignment.
* **Persons (RCH-02).** The holder and suggested persons are named only to
  who sees the team's persons; others read "someone in the team holds it".

# Commands

| Command | Door | Space |
|---|---|---|
| `tickets.routing.show` | `GET /api/tickets/{ticket_id}/routing` | object |
| `tickets.pull` | `POST /api/spaces/{space_id}/tickets/pull` | path |
| `tickets.assign` | `POST /api/tickets/{ticket_id}/assignment` | object |
| `tickets.release` | `DELETE /api/tickets/{ticket_id}/assignment` | object |
| `tickets.route` | `POST /api/tickets/{ticket_id}/route` (`to_space_id`) | object (the source space) |

Pages: the ticket page shows the panel "Verteilung" to the team; the
queue has the button "Nächstes Ticket ziehen".

# Abuse potential [V]

| # | Risk | Answer | Test |
|---|---|---|---|
| D1 | Taking over a ticket someone else holds | unique holder, `409`; only the holder or `tickets.route` gives back | `a_member_assigns_themselves_and_nobody_takes_it_over`, `the_holder_or_the_head_gives_a_ticket_back` |
| D2 | Two people take the same ticket at once | one statement with `ON CONFLICT DO NOTHING`; pulls skip locked rows | `two_assignments_at_once_leave_one_holder`, `two_pulls_at_once_take_two_tickets` |
| D3 | Pushing without the right, or into a hidden space | `tickets.route` for both teams (`403`), target visible and bundle on (`404`) | `the_department_head_pushes_a_ticket_to_another_team`, `no_push_into_a_space_where_tickets_are_off` |
| D4 | Pulling tickets of another team | only members of the space's team (`403`), invisible space `404` | `the_team_pulls_the_oldest_free_ticket` |
| D10 | Handling one's own request as the team | the requester role wins; pull skips own requests | `a_member_does_not_distribute_their_own_request` |
| D5 | The requester or a viewer from above learns who works on it (RCH-02) | requester `404`; holder and persons only with sight of the team's persons | `the_routing_view_shows_holder_targets_and_suggestions` |
| D6 | A suggester injects a target the reader may not use | suggestions filtered to the reader's targets and visible members | `suggestions_name_only_allowed_targets`, `the_routing_view_shows_holder_targets_and_suggestions` |
| D7 | REST and MCP differ | one command each, both doors tested | `rest_and_mcp_answer_alike` |
| D8 | Switch bypassed | registry switch of the ticket's space blocks every routing command | `the_switch_of_the_space_blocks_the_distribution` |
| D9 | Mass pulls or pushes | write limit per account on every write command (#237) | `every_write_command_is_limited_per_account_on_both_doors` |

* A push changes which desk name the requester reads; it does not tell
  them the team.
* History of pushes and assignments is not recorded yet; it joins the
  event log with a later slice.
