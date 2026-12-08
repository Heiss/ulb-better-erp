---
type: Specification
title: ULB-BETTER-ERP - overview and legend
description: Purpose, scope, sources and the legend of the markers for the requirements analysis.
tags: [overview, requirements, legend]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
sources:
  - id: req
    resource: uploads/Anforderungen_Stakeholder-Plattform.md
    title: Anforderungen Stakeholder- und Workflow-Plattform (ULB), Stand 08.12.2026
  - id: ref
    resource: https://github.com/nova-imperium-game/nova-imperium/tree/aef2f4dd
    title: Reference project nova-imperium, main at aef2f4dd
  - id: ref-summary
    resource: uploads/so-arbeiten-wir.md
    title: Nova Imperium - so entwickeln wir (summary of the reference setup)
  - id: okf
    resource: https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md
    title: OKF v0.2 (checked at cda573b, 2026-12-08)
---

# Purpose

An internal platform for the software engineering department of a
scientific library (ULB) that replaces three tools for its own work:

* **Jira**: tickets, work items, boards (modules 1, 2, 7 of [req]).
* **Confluence**: wiki and documentation (module 3 of [req]).
* **SAP**, limited to people capacity planning (module 12 of [req]) **[U]**:
  the owner wrote "SAP"; the project topic says "capacity planning for
  people". Nothing in [req] asks for finance, purchasing or HR master data
  (GRD-12 excludes costs, GRD-13 excludes assets).

GitLab stays the development platform. The platform also acts as a ticket
system with mail (SMTP, Outlook/Exchange), "like Stalwart" (owner,
2026-12-08).

# Legend of the markers

Same legend as the reference project ([ref], `okf/overview.md`):

* **[E]** Decision: explicitly stated by the owner, with source.
* **[V]** Proposal: by the assistant, not confirmed.
* **[U]** Unverified: a claim not proven yet, or a reading of an ambiguous
  statement.

An "E" in [req] is a requirement the owner decided in the concept phase
(26.-27.11.2026, review rounds 1-22). An "E" from 2026-12-08 is a statement
of the owner in this project.

# Fixed key points

* **[E]** Implementation in Rust with Laravel for Rust, even though it is
  beta (owner, 2026-12-08, https://laravel.com/rust/docs/installation). Its
  default client is Inertia + React + TypeScript
  ([Rust stack](/architecture/stack.md)).
* **[E]** MCP interface and a package for AI to drive the web client and
  see the effect in a Playwright browser (owner, 2026-12-08; GRD-14).
* **[E]** Only available in a test environment (owner, 2026-12-08).
* **[E]** Documentation as an OKF bundle; deterministic tests, mutation
  tests, Playwright e2e; CI/CD on GitHub, repository `Heiss/ulb-better-erp`
  (owner, 2026-12-08).
* **[E]** Small core, large feature bundles with explicit dependencies;
  patterns for fast iteration and few merge conflicts (owner, 2026-12-08).
* **[E]** Must hold thousands of concurrent users (owner, 2026-12-08).
* **[E]** The setup of nova-imperium is the model (owner, 2026-12-08:
  "Dort siehst du wie ich das Setup haben möchte").
* **[E]** User interface German (SVC-08, UX-06 [U] for the whole UI);
  code and docs English as in [ref] **[V]**.
* **[U]** The repository `Heiss/ulb-better-erp` is public and empty
  (anonymous clone worked, no commits, 2026-12-08). A public repository
  must not hold names, internal hostnames or personal data of the ULB.
