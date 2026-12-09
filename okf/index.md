---
okf_version: "0.2"
---

# Overview

* [Handoff to the next model](/handoff.md) - start here when taking over: goal, architecture, picking work, CI and merge rules, state of 2026-12-09, open owner items
* [Overview and legend](/overview.md) - purpose, scope, sources, legend of the markers (E/V/U)
* [Open points](/open-points.md) - the questions that block, with a recommendation each

# Requirements

* [Requirements map](/requirements/map.md) - every module of the requirements file mapped to a bundle, with its status
* [Scope of 2026-12-08](/requirements/scope-2026-12-08.md) - what the owner added: Rust, Jira/Confluence/SAP alternative, GitLab as development platform, mail ticketing like Stalwart, MCP, test environment, thousands of users
* [ERP scope](/requirements/erp-scope.md) - owner decisions on the ERP scope: PostgreSQL, GitLab as store of work items, own Exchange and SMTP, new bundles, organisation units
* [Flexible Kanban boards](/requirements/flexible-boards.md) - owner requirement of 2026-12-09: columns and lanes from any field or DocType field, automatic and manual columns, rule columns, drag runs Jira-like transitions
* [Conflicts and gaps](/requirements/conflicts.md) - where the requirements file and the new scope disagree, and what is missing

# Architecture

* [Core and feature bundles](/architecture/bundles.md) - the small core, the bundles, their dependency graph and build order
* [Rust stack](/architecture/stack.md) - framework, data, sandbox, MCP, tests, mapped from the reference project [V]
* [DocTypes](/architecture/doctypes.md) - user-adaptable document types as a bundle, data in jsonb, no runtime DDL
* [Security zones](/architecture/zones.md) - zone N and zone V3 for personnel data: two deployments of one code base, separate stores, network separation
* [Integration and workflows](/architecture/integration-workflows.md) - REST API with OpenAPI, MCP, signed webhooks, own flow designer, document workflow engine
* [Identity](/architecture/identity.md) - sign-in through OIDC, local accounts for test and demo, account kinds, sessions, red-team
* [Organisation units and institutes](/architecture/organisation.md) - one tree, levels as data, visibility between institutes, central and decentral editing, REST endpoints
* [Roles and permissions](/architecture/roles.md) - roles defined at run time, assigned per unit, escalation rules, RCH-02, commands
* [References and badges](/architecture/references.md) - typed IDs like WI-405, badge resolvers per type, short info, links on both sides, no leak of hidden data
* [Outbox](/architecture/outbox.md) - side effects (mail, GitLab, webhooks) recorded in the change's transaction, delivered by a job with retries, backoff, dedupe keys and an operator view
* [Event log per artifact](/architecture/event-log.md) - append-only history: who, what, when, before/after; GitLab time stamps; refused by the database on change
* [Patterns for low merge conflicts](/architecture/patterns.md) - self-registration, one crate per bundle, append-only files
* [Registry, REST and MCP parity](/architecture/registry.md) - commands, views and switches registered by bundles; one command for REST and MCP; the MCP endpoint
* [Runtime self-registration](/architecture/patterns/runtime-self-registration.md) - inventory::submit! instead of shared route and tool lists
* [Registration by directory](/architecture/patterns/registration-by-directory.md) - a new entry is a new file; a build script generates the list
* [Central lists stay alone](/architecture/patterns/central-lists.md) - a change of a mod list or route file stays alone; modules are declared first as stubs
* [Spaces](/architecture/spaces.md) - one space per team, services as sections, class of a space, slots that bundles fill, navigation
* [Application shell](/architecture/shell.md) - layout, navigation, chat column, light/dark, translation layer, V3 band
* [Changelog with reasons](/architecture/changelog.md) - in-app view "Änderungen", fragment schema with the mandatory reason "warum", REST and MCP

# Design system

* [Design system](/design/index.md) - UI and UX rules element by element, each with its deterministic check, UX metrics and scenarios

# AI control

* [AI control of the web client](/ai-control/index.md) - how an AI drives and evaluates the web client in test environments

# Operations

* [Standing rules](/ops/standing-rules.md) - read first: every problem becomes a deterministic test or CI check; build threads only from the queue
* [How we work](/ops/workflow.md) - roles, issues and labels, pull requests, review, merge, release, Renovate; adapted from nova-imperium
* [Repository layout and bundles](/ops/bundles.md) - Laravel application at the root, framework-free core, one Laravel package per bundle
* [Laravel for Rust](/ops/laravel.md) - framework version, conventions, commands, where it conflicts with the bundle layout
* [CI, gates and ratchets](/ops/ci.md) - the jobs, the CI Gate, mutation floors, what runs when, repository settings the owner sets
* [Deployment with Docker Compose](/ops/deployment.md) - scratch images, own CLI, secrets files, demo profile, resource budget
* [Release](/ops/release.md) - release pull request from the fragments, CalVer, tag, image, GitHub release with SBOM and Trivy, release app and its rulesets
* [Migrations](/ops/migrations.md) - migration IDs, append-only, order after the last release, hotfix rule, upgrade test, start guard
* [Rulesets](/ops/rulesets.md) - the repository rulesets taken from nova-imperium, set by the owner
* [Work queue](/ops/queue.md) - cargo xtask queue: what is built next, labels bundle:/wave:
* [Recurring tasks](/ops/recurring.md) - security audit and other tasks at fixed intervals, listed by the queue when due
* [Container image and Compose](/ops/docker.md) - scratch image, own CLI as entry point, NAME_FILE secrets, single-host Compose with demo profile, image and Compose checks, Trivy and SBOM in CI
* [Merge conflicts](/ops/merge-conflicts.md) - cargo xtask conflicts: pairwise conflicts of open pull requests, when a PR fails, ratchet
* [Code review](/ops/code-review.md) - review with the mattpocock/skills code-review skill, findings first caught by a test
* [Reference setup adapted](/ops/reference-setup.md) - what is taken from nova-imperium, what is changed for Rust, what is dropped
* [Testing](/ops/testing.md) - deterministic, mutation, Playwright, load; gates and floors
* [Load test](/ops/load-test.md) - ulb-load: scenario files per bundle, thresholds, CI smoke, how to run, measured results

# Log

* [2026-12-08 repository setup](/log/2026-12-08-repo-setup.md) - scaffold, tooling, CI
* [2026-12-08 scratch image](/log/2026-12-08-scratch-image.md) - scratch image with the own CLI, secrets as files, image checks
* [2026-12-08 Compose setup](/log/2026-12-08-compose.md) - single-host compose.yaml, demo profile, memory budget, Compose smoke
* [2026-12-08 Trivy and SBOM](/log/2026-12-08-trivy-sbom.md) - cargo-auditable binary, Trivy on image and repository, CycloneDX SBOM
* [2026-12-08 requirements analysis](/log/2026-12-08-requirements-analysis.md) - first version of this bundle
* [2026-12-08 release workflow](/log/2026-12-08-release-workflow.md) - release app workflow, release xtasks, tag and hotfix rulesets
