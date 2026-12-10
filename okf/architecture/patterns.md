---
type: Architecture
title: Patterns for low merge conflicts
description: The patterns that let bundles be added as new files without edits to shared lists, adapted from patterns 10 and 13 to 16 of nova-imperium.
tags: [architecture, patterns, merge-conflicts]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
---

nova-imperium reached few merge conflicts by letting features register
themselves (its patterns 13 to 16) and by append-only files. Adapted **[V]**:

1. **One crate per bundle.** A feature PR changes files of one crate, plus
   its tests, OKF page, changelog fragment and log file.
2. **Self-registration.** A bundle is a Laravel for Rust package; its
   `ServiceProvider::register` adds migrations, console commands and
   events; its REST/MCP commands, views and switch register themselves with
   `inventory::submit!` in the application's registry
   ([runtime self-registration](/architecture/patterns/runtime-self-registration.md),
   [D] 2026-12-08, replaces "through `core`"). The app's provider list is generated from the
   workspace (`build.rs`/`xtask`), so no shared file names a bundle by hand. The
   Inertia pages of a bundle live in its own folder; the client's page index
   is generated, like nova-imperium pattern 16.
3. **Ports in core, adapters in bundles.** GitLab, mail, Nextcloud, ERPNext,
   Grafana, uniGPT are traits in `core`; tests use in-memory fakes, e2e uses
   real containers.
4. **Commands and events.** Every write is a command with its checks as a
   pure function and emits events into the event log (history, metrics,
   notifications read events, not each other).
5. **Repository per aggregate**, one transaction per command (nova pattern 8).
6. **Migrations per bundle**, append-only, IDs by UTC minute + name, with a
   declaration of what they do to existing data (nova #653).
7. **Append-only files for shared records:** one changelog fragment per PR
   (`changes/`), one log file per entry (`okf/log/`), one OKF page per
   bundle.
8. **Feature switch per bundle**, checked by the registry: a switched-off
   bundle's routes and tools refuse, its views hide, data stays.

Each pattern measured and built gets its own page in
`okf/architecture/patterns/`; the CI measures conflicts between open pull
requests ([merge conflicts](/ops/merge-conflicts.md)):

* [Registration by directory](/architecture/patterns/registration-by-directory.md)
* [Central lists stay alone](/architecture/patterns/central-lists.md)
* [No new shared lists](/architecture/patterns/shared-files.md): the CI
  finds a file that many merges edit before it makes pull requests conflict
