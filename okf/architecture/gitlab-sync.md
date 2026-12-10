---
type: Architecture
title: Bundle gitlab-sync
description: GitLab as the store of work items - the configured instance, its health check for the operator, groups as department, teams and projects linked to organisation units, contract tests on recorded answers; slice #18.
tags: [architecture, bundle, gitlab, organisation, operator]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T07:00:00Z }
sources:
  - id: issue-18
    resource: https://github.com/ulb-better-erp/ulb-better-erp/issues/18
    title: "gitlab-sync: GitLab connection and group structure"
  - id: gitlab-api
    resource: https://docs.gitlab.com/api/rest/
    title: GitLab REST API v4 (metadata, groups, descendant groups, group projects)
---

# Scope

Bundle 1 of [bundles](/architecture/bundles.md) (GRD-01, GRD-03, GRD-10).
GitLab is the store of work items (Q1, [open points](/open-points.md));
the platform reads it and, from #19 on, writes through the
[outbox](/architecture/outbox.md). Slice #18 brings the connection, the
operator's health check and the group structure. Code: the crate
`crates/bundles/gitlab-sync` (rules, requests, recorded answers) and the
glue `src/bundles/gitlab_sync/` ([repository layout](/ops/bundles.md)).

# Connection [D]

* Settings `GITLAB_URL`, `GITLAB_TOKEN_FILE`, `GITLAB_ROOT_GROUP`: none
  set means no GitLab (state `not_configured`); some set is an error.
  The token is read from its file for every call, never from the
  environment, so a renewed token needs no restart and never reaches a
  log. Production refuses plain `http://`.
* A wrong setting does not stop the start: GitLab may be set up after the
  platform, and the rest of the platform keeps running. The health check
  shows it as `misconfigured`. Reason: unlike the zone settings, nothing
  of the core depends on GitLab.
* Requests: `GET` only in #18, header `PRIVATE-TOKEN`, no redirect
  followed (it would carry the token elsewhere), timeout 10 s, lists read
  with `per_page=100` along `x-next-page`, at most 100 pages.
* Health, states worst first: `misconfigured`, `failing` (no answer, token
  refused, root group missing), `degraded` (works, but no enterprise
  edition: GRD-03 needs Ultimate for custom fields, epics and custom
  status), `ok`, `not_configured`. It shows URL, root group, version,
  revision, edition and problems; never the token or the token file.

# Groups as the organisation [D]

* GRD-10 orders GitLab like the organisation: the root group is the
  department, its direct subgroups are the teams, a team's projects are
  every project below its group. Deeper subgroups stay part of their team
  (GitLab allows them for ordering projects). A project directly in the
  root group belongs to no team and is shown as a problem, not refused.
* Organisation units ([organisation](/architecture/organisation.md)) are
  linked to these groups one to one, stored in `gitlab_group_links`
  (class V2): first the department's unit to the root group, then units
  strictly below it to team groups; the department's link is removed
  last. A deleted unit loses its link. A link to a group that is no
  longer the department or a team is shown as a problem.
* Linking checks against GitLab as it is now, so it needs GitLab to
  answer (`502` otherwise). The platform does not create or move groups
  in #18; writing to GitLab comes with the outbox handlers of #19.

# Commands

All need the root-only key `gitlab_sync.manage`, like the outbox's operator
view; REST and MCP alike ([registry](/architecture/registry.md)).

| Command | REST | What |
|---|---|---|
| `gitlab_sync.health` | `GET /api/gitlab/health` | The health check; console `gitlab:health` (exit 1 unless `ok` or `not_configured`) |
| `gitlab_sync.structure` | `GET /api/gitlab/structure` | Department -> teams -> projects with linked units and problems |
| `gitlab_sync.links.store` | `POST /api/gitlab/links` | Link a unit to the root group or a team group |
| `gitlab_sync.links.destroy` | `DELETE /api/gitlab/links/{link_id}` | Remove a link |

No page yet: the operator works through REST, MCP or the console, as for
the outbox (#152). People see GitLab data through the work items (#19).

# Tests: no live GitLab in CI

Contract tests replay recorded answers (`crates/bundles/gitlab-sync/recorded/*.json`,
shapes as GitLab's REST API documents them, made-up ids and names): the
crate's tests through a replaying transport, `tests/gitlab_sync.rs`
through a fake HTTP server that serves the same files and answers `401`
to a request without the token of the token file. A new GitLab call adds
its answer to a cassette first. **[U]** The cassettes were written from
the API documentation, not recorded from a running GitLab Ultimate;
re-recording them against the test environment's GitLab (C5 in
[conflicts](/requirements/conflicts.md)) is open.

# Abuse potential [D]

| # | Risk | Answer | Test |
|---|---|---|---|
| G1 | Someone without the right reads GitLab's structure or relinks units | Root-only key, checked in every command, both doors | `without_the_key_every_command_is_refused` |
| G2 | The token leaks through the health check, a log or an error | Token only in the file and the request header; never in answers, messages or `Debug` | `a_healthy_gitlab_shows_version_and_edition_never_the_token`, `the_token_is_one_line_of_visible_characters`, `the_operator_sees_states_in_snake_case_and_never_the_token_file` |
| G3 | A redirect or plain HTTP carries the token elsewhere | No redirect followed; `https` required in production | `plain_http_only_outside_production` |
| G4 | A unit of another division is linked into the department's GitLab | Team units must lie strictly below the department's unit; one link per unit and per group | `the_department_is_linked_first_then_its_teams_below_it`, `links_are_one_to_one_and_only_to_department_or_team`, `links_follow_the_organisation` |
| G5 | A hostile or broken GitLab makes the platform read without end | At most 100 pages per list, timeout 10 s | `an_endless_list_is_cut_off`, `a_page_that_points_back_ends_the_list` |
| G6 | Mass link changes | Every write command counts against the account's write limit (#237) | `every_write_command_is_limited_per_account_on_both_doors` |
| G7 | The bundle switched off still touches objects | The instance switch refuses before any hook | `an_instance_switch_refuses_before_the_hook`, `every_switch_blocks_every_command_and_view_of_its_bundle` |
