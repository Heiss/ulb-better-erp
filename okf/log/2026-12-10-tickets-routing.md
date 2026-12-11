---
type: log-entry
date: 2026-12-10T09:40
kind: Decision and code
issues: [48, 52]
---

Distribution of tickets (TKT-10) built on the tickets base: a holder per
ticket, the team pulls the oldest free ticket, members assign themselves
and give back, the department head pushes to another team with the new
key `tickets.route`, and a slot `RoutingSuggester` for ai-agent. Decided
[V]: pulling and taking need membership of the team itself; a push ends
the assignment. Page: [ticket distribution](/architecture/tickets-routing.md).

Two findings of this slice became generic checks: every command call of
the web client goes through `resources/js/http/command.ts`, which always
sends a JSON body on a write (a POST without one got 415), and `fetch`
elsewhere fails `command.test.ts`; an e2e file that creates spaces names
no team a CI workflow step uses as its fixture
(`resources/js/ci/shared-fixtures.test.ts`; the e2e suite had taken the
load test's Team 1.1.2). A third: the registry tests that walk every command as one
account ran into the write limit once `tickets.pull` joined; every such
walk now runs with the highest limit, enforced by
`every_walk_over_all_commands_sets_its_write_limit`.
