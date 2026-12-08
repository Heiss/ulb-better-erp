---
type: Analysis
title: Conflicts and gaps
description: Where the requirements file of 26.-27.11. and the scope of 2026-12-08 disagree, what is missing, and the working decision for each until the owner answers.
tags: [requirements, conflicts, gaps, red-team]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
---

# How to read

Each item names both sides with their source, a working decision **[V]**
the build follows until the owner decides, and whether it **blocks**. A
blocking item is listed in [Open points](/open-points.md).

# Conflicts between the requirements file and the new scope

## C1 Language: TypeScript vs Rust - blocks: no

* GRD-05 [E]: "komplett in TypeScript für Frontend und Backend".
* S4 [E] 2026-12-08: Rust; web client in "Laravel rust".
* **[V]** The newer statement wins: Rust. GRD-05 counts as changed.
* **[E]** "Laravel rust" is Laravel for Rust, the full-stack basis for server and client, used although it is beta
  (owner, 2026-12-08, twice: framework, then "macht doch auch das Backend"). Docs version 0.x, breaking changes possible before
  1.0, Rust 1.99+, built on Axum and Tokio.
* Consequence: its default client is Inertia + React + TypeScript + Vite.
  The browser code is TypeScript; "Rust only" holds for the server.
* Consequence: AUT-06 (automations in JavaScript [E]) stays; the Rust
  server must embed a JavaScript sandbox ([Rust stack](/architecture/stack.md)).
* Consequence: Playwright has no maintained Rust binding **[U]**; the e2e
  tests and the AI driver package are TypeScript as well.
* Risk **[V]**: a beta framework under the whole product. Bundles use its
  APIs through the core (router, queue, mail, DB) so a breaking release
  touches few files; the version is pinned exactly, Renovate opens majors and
  0.x minors only on the owner's tick, as in nova-imperium.

## C2 GitLab: data platform vs development platform - settled

* **[E]** (owner, 2026-12-08 16:37): GitLab is the store of work items; the
  platform also changes them through its decisions and actions. The
  proposal below holds; writes go to GitLab first, the read model follows
  through webhooks.


* GRD-01, GRD-07, GRD-09 [E]: GitLab is the data platform; work items, even
  without code, are stored in GitLab; the platform is a second view.
* S1/S2 [E]: a Jira alternative, GitLab "als Entwicklungsplattform".
* The wording of S2 allows both: (a) GitLab stays the store of work items
  (GRD-01 holds), or (b) the platform owns tickets and work items and links
  to GitLab issues and MRs.
* Load: with (a), thousands of concurrent users read through the GitLab API
  (rate limits, latency against TKT-04 "ohne Ladezeiten").
* **[V]** (a) with a local read model: GitLab is the system of record for
  work items, the platform keeps a projection updated by webhooks, writes
  go to GitLab first. This keeps GRD-01 and meets TKT-04.

## C3 Storage: SQLite vs thousands of concurrent users - settled

* **[E]** (owner, 2026-12-08): "PostgreSQL ist super." GRD-02 (SQLite)
  counts as changed. PostgreSQL is also the default of Laravel for Rust.


* GRD-02 [E]: enrichment in SQLite. Prototype assumption: chat in SQLite.
* S10 [E]: thousands of concurrent users.
* SQLite allows one writer at a time and one host. Chat (CHT-01), ticket
  mail intake and audit write often. [req] section 18 asks itself whether
  SQLite suffices for chat.
* **[V]** PostgreSQL behind a repository trait per aggregate; SQLite only
  for the single-binary developer mode. This replaces an [E] and needs the
  owner.

## C4 Mail "like Stalwart" - settled; direction decided [D] (Q7)

* **[E]** (owner, 2026-12-08 16:37): "Die Plattform spricht selbst Exchange
  und smtp." No mail server between the platform and Exchange.
* **[U]** Direction: (1) the platform is a client of the ULB's Exchange
  (EWS or Graph for mail and calendar, SMTP out); or (2) the platform is a
  server Outlook connects to. (1) is the size of a bundle, (2) the size of
  a product. Working decision **[V]**: (1).
* **[V]** Test environment: Stalwart 1.2 implements EWS, ActiveSync and
  MAPI over HTTP, so it can stand in for Exchange in CI. Whether its EWS
  matches Exchange closely enough for our calls is [U].
* Earlier analysis, kept for the record:


* TKT-11 [E]: requests also without login, by mail. KAD-08 [E]: announce by
  mail. SVC-05 [E, partly open]: Exchange hard to connect, Stalwart with a
  function account and SAML/LDAP wished. KAD-02: Open-Xchange or Stalwart
  later.
* S3 [E] 2026-12-08: ticket system with mail via SMTP and Outlook/Exchange,
  "fungiert wie stalwart".
* Readings:
  1. The platform is a mail client of a function mailbox: SMTP out,
     IMAP/EWS/Graph in from Exchange.
  2. The platform runs or embeds Stalwart (Rust, AGPL-3.0 [U]) as its mail
     and calendar server; Exchange/Outlook users reach it like an Exchange
     server (Stalwart 1.2, Nov 2026: MAPI over HTTP, EWS, ActiveSync,
     Autodiscover; no NTLM/Kerberos).
  3. The platform itself speaks Exchange protocols to Outlook. Out of scope
     in size.
* **[V]** Reading 1 as the mail-gateway bundle with a port trait; Stalwart
  as the SMTP/IMAP/CalDAV server of the test environment (it also serves as
  the mail sink of the e2e tests, as nova-imperium uses a local SMTP sink).
* License: if Stalwart code is linked into the binary, AGPL applies to the
  platform **[U]**; running it as a separate container avoids that.

## C5 "Only a test environment" vs replacing OTRS, Jira, SAP - blocks: no

* TKT-01 [E] replaces OTRS; S1 replaces Jira, Confluence, SAP.
* S6 [E]: only available in a test environment.
* **[V]** This project builds and runs the platform in test environments
  only (CI, preview per PR). Migration from OTRS/Mattermost (open in [req]
  section 18) is out of scope until the owner says otherwise.
* Consequence: the test environment needs its own GitLab. GRD-03 needs
  GitLab Ultimate (custom status, custom fields, epics). A GitLab container
  in CI needs an Ultimate licence or the Ultimate-only parts fail **[U]**.

## C6 Sign-in - blocks: no

* GRD-15 [changed] and RCH-03 [E]: stakeholders work only in the platform,
  without GitLab rights. TKT-11 [E]: requesters with Uni login or mail.
* [req] section 18: central IdP (Shibboleth, LDAP) open.
* **[V]** OIDC as the one sign-in port; in the test environment the GitLab
  instance is the OIDC provider for teams, local accounts for stakeholders
  and requesters. Writes of stakeholders go to GitLab with a technical
  account; the platform audit names the person (as [req] GRD-15 notes).

## C7 "SAP alternative" vs ERPNext - changed

* **[E]** (owner, 2026-12-08 16:37): the SAP alternative is configurable
  like ERPNext and covers personnel, training, skills, rooms and buildings,
  telephony ([ERP scope](/requirements/erp-scope.md)). The text below is
  the earlier state.


* KAP-05 [E]: working times will be in ERPNext. KAP-02 [E]: absences by
  hand.
* S1: SAP alternative.
* **[V]** The capacity bundle is the "SAP" part; ERPNext is a later import
  port, absences by hand first. No payroll, no finance (GRD-12).

## C8 uniGPT vs the AI package - blocks: no

* GRD-14 [E]: uniGPT of Uni Münster for MCP and in-app AI; tool calling
  unverified ([req]).
* S5 [E]: an AI package to drive the web client in Playwright.
* **[V]** Two parts: (1) the product MCP server (tools per bundle, the
  rights of the calling person), model-neutral; (2) a dev/test package
  (`tools/ai-driver`, TypeScript) that starts the app with seed data and
  drives it through Playwright for agents such as Claude Code. uniGPT is a
  configured LLM endpoint, not a dependency of tests.

## C9 Public repository vs internal content - blocks: no

* `ulb-better-erp/ulb-better-erp` is public (2026-12-08).
* [req] names internal tools, people's roles and services of the ULB.
* **[V]** Like nova-imperium: no names, mails, internal hostnames, tokens
  in the repository; seed data is invented and marked as such. The
  requirements file itself is not committed; the OKF cites requirement IDs.

## C14 Rooms and buildings vs "kein Asset-Management" - decided [D] (Q9)

* GRD-13 [E]: "Lass Asset raus."
* ERP-05 [E]: room and building management.
* Rooms and buildings are usually part of facility or asset management.
* **[V]** Reading: rooms and buildings as places (structure, capacity,
  equipment as text, booking for cadences KAD-*), no inventory of devices,
  no depreciation.

## C15 ERPNext as data source vs a platform that does what ERPNext does - decided [D] (Q11)

* KAP-05 [E]: working times will be kept in ERPNext ("wir werden erpnext
  nutzen").
* ERP-01, ERP-02 [E]: the platform has personnel management, configurable
  like ERPNext.
* Either ERPNext stays the HR system and the platform imports, or the
  platform replaces it for the department. **[V]** Platform keeps
  personnel data for the department, ERPNext import stays as a port.

## C16 Personnel data in a tool without a staff council agreement - blocks: production, not the test environment

* **[E]** (owner, 2026-12-08 16:58): personnel data is class V3 and lives
  in a separate, shielded zone ([Zones](/architecture/zones.md)). The
  text below is the earlier state.

* G1 already noted it for capacity; ERP-02 to ERP-06 add personnel files,
  training and skills ratings. **[V]** Test data only; the personnel
  bundles are off by default; field-level rights (D6).

## C17 A department tool vs the whole two-tier library - settled; visibility decided [D] (Q12)

* **[E]** (owner, 2026-12-08 16:40): "Beides. Eigene Nutzer arbeiten darin
  und zentral und dezentral werden die Daten bearbeitet." Both columns of
  the table below apply: institutes are organisation units with their own
  users, and the central library edits their data too.
* **[V]** Consequence: every role assignment is scoped to an organisation
  unit with inheritance downwards (a central role on the root reaches all
  institutes); DocType overlays per organisation unit.
* **[U]** Whether one institute may see another's data: default proposed
  **[V]** no, central yes.


* [req] is written for the software engineering department and its
  stakeholders; SVC-10 [E] keeps the service catalog to the ULB.
* ORG-01 [E] (owner, 2026-12-08 16:39): the whole library's internal
  processes and its institutes.
* **[U]** Reading of "zweischichtig": a central library plus institute
  libraries of the university. Not confirmed.
* What it changes, by model:

| Topic | Institutes only as records of the central library | Institutes work in the system themselves |
|---|---|---|
| Rights | roles as today, institutes are organisation units and CRM-like records | every role assignment is scoped to an organisation unit; an institute admin role; data of one institute invisible to another by default |
| DocTypes | one set of definitions and overlays | overlays per institute (like Frappe's per-site customization), shared standard definitions |
| Organisation model (STR-02) | add institutes as a branch outside the line organisation | organisation tree with two roots or a tenant level above it |
| Load target (Q4) | staff of the central library | plus staff of all institutes; numbers needed |
| Data protection (G1, C16) | unchanged | processing for other units of the university, separate agreement likely [U] |

* Earlier working decision, now confirmed in its direction: rights and
  DocType overlays scoped to an organisation unit from the start.

## C18 Library tool vs product for any company - blocks: no

* [req] and ORG-01 [E] describe the ULB: German only (UX-06, SVC-08),
  library terms (Dezernat, Stabsreferat), Flight Levels for its structure.
* GEN-01 [E] (owner, 2026-12-08 16:44): "Im besten Fall kann die Software
  für riesige Firmen eingesetzt werden aber auch in Mittelstand
  Unternehmen."
* Tension: very large companies usually have far more than 2,000
  concurrent users; the stated target is 2,000 [E], larger is a later goal
  **[V]**.
* **[V]** Keep the ULB as the first configuration, not as code: the
  organisation tree, its level names and the roles are data; texts go
  through a translation layer with German as the only shipped language
  (UX-06 holds); no ULB names in code (also C9).
* **[V]** Horizontal scaling stays a design rule (stateless app instances,
  PostgreSQL as the only shared state); the load test runs at 2,000.

## C19 Capacity planning needs personnel data, the board must not get it - decided [D]

* KAP-01, KAP-03, KAP-05 need working time and absences (V3); the board in
  zone N adjusts WIP limits (KAP-03) and shows "Kapazität zugesagt"
  (KAP-06).
* SEC-02 [E]: no V3 data out by operating error.
* **[D]** Capacity runs in V3; only the results of approved classified views
  reach N ([Zones](/architecture/zones.md), point 8, SEC-09). Once a view
  is approved, KAP-03 adjusts WIP limits automatically again; the approval
  of the view replaces a release per value.

# Conflicts inside the requirements file

Taken from [req] section 20, unchanged, with the working decision:

| ID | Conflict | Working decision |
|---|---|---|
| C10 | GRD-15 vs RCH-03 (stakeholder GitLab account) | RCH-03 wins (newer) [V] |
| C11 | TKT-07 vs TKT-08 (flows by service team vs central) | central catalog of flows and SLAs, editing right is a role the service team can hold [V] |
| C12 | GRD-11 vs prototype (one team per service) | GRD-11 [E] holds; prototype data is not a requirement |
| C13 | AUT-02 vs STK-02 (CI trigger by stakeholders) | trigger is a permission of a role, default: team member [V] |

# Gaps

Not in [req] nor in the new scope, but needed to build:

* **G1 Personal data and staff council.** Capacity, tickets and metrics hold
  personal data; [req] section 18 says the agreement is not done. Test data
  only until then [V].
* **G2 Accessibility.** [req] section 19 notes BITV NRW / WCAG 2.1 AA as
  likely mandatory; not decided. **[V]** axe in Playwright as in
  nova-imperium.
* **G3 Non-functional numbers.** **[E]** (owner, 2026-12-08 16:44): 2,000
  concurrent users. **[V]** p95 < 300 ms for reads, < 1 s for writes, chat
  delivery < 1 s; no latency was named by the owner.
* **G4 Search.** UX-03 wants search; scope (which artifacts, full text) not
  stated. **[V]** PostgreSQL full text over titles and bodies.
* **G5 Notifications.** CHT-03 "jeder kriegt es mit", TKT-06, KAD-08: no
  channel list. **[V]** in-app plus mail.
* **G6 Backup, retention, deletion.** Not stated; test environment only, so
  deferred [V].
* **G7 Feature switches.** nova-imperium switches per round; here **[V]**
  per instance and per space, every bundle outside the core has one.
* **G8 Abuse review.** nova-imperium checks every feature for abuse; here
  **[V]** a "Rights and privacy review" section per bundle page (who sees
  what, RCH-02, KAP-07, KPI-05).
