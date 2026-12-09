---
type: Policy
title: Recurring tasks
description: Tasks that come back at a fixed interval (security audit and others); cargo xtask queue lists them with priority when due.
tags: [process, loop, security, recurring, priorities]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T07:30:00Z }
sources:
  - id: owner-2026-12-09
    resource: project thread "Add recurring tasks to work queue", 2026-12-09 07:03 UTC
    title: "Owner: the queue must also say when a security audit is due again; recurring tasks with priority; Claude picks further tasks and sensible intervals"
---

# Decisions

* **[E]** Recurring tasks such as the security audit are listed by
  `cargo xtask queue` with priority when they are due, so they are not
  forgotten (owner, 2026-12-09 07:03 UTC).
* **[D]** The tasks and intervals below, decided by Claude under owner
  delegation (2026-12-09). The owner changes them by editing the table.
* **[D]** Deterministic: the due day comes only from data in the repository
  and the time of the snapshot, never from randomness or a hidden state.
  * Done record: an entry of the update log (`okf/log/`) with the front
    matter field `recurring: <task>`. The day of its `date` is the day the
    task was done; the latest such entry counts.
  * Due day: last done + every; never done: the column "First due".
  * Due when the day of the snapshot is on or after the due day.
* **[D]** A due task is a buildable entry of **stage 2, wave 1** (like
  `prio:hoch`, ahead of later waves); the earliest due day first. A task with
  an open pull request from exactly the branch `claude/recurring-<task>` is
  in progress and not offered again. The Markdown header counts the due
  tasks ("Recurring tasks due: N").
* **[D]** At most **one** recurring package per run, so at least three of
  the four builders stay on features. The others wait for the next run.
  That one package comes right after stage 1 and before the repairs of own
  pull requests, so a queue full of repairs never hides it. A pull request
  from a branch `claude/recurring-…` takes no build slot, with or without
  the label `infrastructure` (`takes_slot`, tested).
* **[D]** CI: a pull request from `claude/recurring-<task>` must add its
  done record (`cargo xtask recurring-done`, job "Fragments and OKF log").
  Without it the merge would leave the task due and offered again.
* **[D]** A done record without a valid `date` fails like an unknown task.
* **[D]** Run the queue on a fresh `main`: done records come from the
  checkout, pull requests from GitHub; a stale checkout offers a task that
  was just done.
* **[D]** A log entry naming an unknown task fails the queue and the tests
  (`cargo test -p xtask`), as does a broken table below.
* **[D]** The first due days are spread over four weeks, so the tasks do
  not all come at once; the security audit is due at once, it was never done.
* **[D]** Security audit every 14 days, not 30: about 35 pull requests
  merged on 2026-12-08 alone, many of them on sign-in, roles, zones and
  secrets. Daily automation (CodeQL, Trivy, cargo deny, gitleaks) stays; the
  audit is the review no tool does.
* Standing rule ([standing rules](/ops/standing-rules.md)): every finding of
  a recurring task becomes a deterministic test or CI check in the same
  pull request or a `blocks-ci` / `follow-up` issue. Close the task with its
  log entry in that pull request.

# Tasks

The queue reads this table. Column "Task" is the key (lower case, digits,
`-`), "Every (days)" a whole number from 1, "First due" a date.

| Task | Every (days) | First due | What |
|---|---|---|---|
| security-audit | 14 | 2026-12-09 | Security review of everything merged since the last audit (`/security-review`, sign-in, sessions, roles, zone V3 separation, secrets handling); open CodeQL and Trivy findings. |
| dependency-review | 14 | 2026-12-11 | What the automation leaves: Renovate pull requests that stay open or fail, every exception in `deny.toml` and every Trivy ignore still justified, release notes of the Rust toolchain and of `laravel-rust` (beta) for breaking changes. |
| mutation-survivors | 14 | 2026-12-12 | Survivors of the last nightly mutation run: kill them with tests, raise `mutation-floors.txt`. |
| conflict-patterns | 14 | 2026-12-13 | Hotspots of `cargo xtask conflicts` and `merge-conflicts.txt` of the last two weeks: apply or add a pattern page so features stop meeting in one file. |
| okf-review | 14 | 2026-12-14 | Stale OKF: `[U]` items, `okf/open-points.md`, pages the code contradicts; fix them or mark them. |
| app-walkthrough | 14 | 2026-12-15 | Use the demo instance with Playwright like a user, compare it with the requirements; every bug becomes a failing test, every gap an issue. |
| flaky-tests | 14 | 2026-12-16 | CI runs of the last two weeks that passed only on a rerun: find the cause and fix it, never skip or quarantine a test. |
| load-test | 30 | 2026-12-18 | Load test against the target of 2,000 concurrent users; build it where it is missing; record the numbers in OKF (#184). |
| license-review | 90 | 2026-12-21 | Licences of the SBOM (Rust and npm) against the use as a public repository beyond the CI check (`cargo deny check licenses`, `cargo xtask npm-licenses`): the allow list of `deny.toml` and every exception in it and in `npm-licenses.txt` still justified. |
| access-review | 90 | 2026-12-23 | Rulesets on GitHub against `.github/rulesets/`, permissions of the apps and of the workflows, environments, secrets, members of the organisation. |
| backup-restore | 90 | 2027-01-06 | Dump and restore the database of the Compose setup, check the data and the separation of zone V3; build the procedure and its test where it is missing. |

# Done record

```
---
type: log-entry
date: 2026-12-09T09:15
kind: Update
recurring: security-audit
---

Security audit of main at <commit>: findings, the tests and checks they became.
```
