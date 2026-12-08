---
type: Architecture
title: Two zones for information classes
description: The normal zone and the shielded V3 zone for personnel data - one-way data flow, network and build separation, the smooth switch, and the red-team of "users barely notice" against "no leak by operating error".
tags: [architecture, security, information-class, v3, personnel, zones]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:05:00Z }
sources:
  - id: owner
    title: Message of the owner in the project, 2026-12-08 16:58 UTC
---

# Requirements

Source of every **[E]**: [owner], 2026-12-08 16:58 UTC.

| ID | Requirement | Marker |
|---|---|---|
| SEC-01 | Data is distinguished by information class; personnel data is class V3: "Bei uns wird nach Informationsklasse unterschieden. Personaldaten sind V3." | [E] |
| SEC-02 | V3 data is stored separately, in a shielded place; an operating error must not let data out: "es kann nicht passieren, dass durch Fehlbedienung Daten raus gehen." | [E] |
| SEC-03 | Extra IP filters and access, ideally network and technical separation. | [E] |
| SEC-04 | Two platforms, one can include the data of the other; the switch between them is smooth through click paths; whoever has the right access and is in the right IP network "merkt es im Grunde nicht". | [E] |
| SEC-05 | There are four classes, V1 to V4: "V1 bis V4". (owner, 2026-12-08 16:59 UTC) | [E] |
| SEC-06 | V4 is data the university may basically never process, because of a very strong impact on its reputation; only with utmost care and measures: "V4 Daten sind, die wir im Grunde niemals verarbeiten dürfen ... Nur mit äußerster Vorsicht und Maßnahmen." (owner, 2026-12-08 16:59 UTC) | [E] |
| SEC-07 | V1 is open data, V2 is intranet: "V1 sind offene Daten, V2 Intranet". (owner, 2026-12-08 17:00 UTC) | [E] |
| SEC-08 | Which data beyond personnel data is V3. | [U], not stated |

# Information class per data element [D]

* Every DocType, every field and every typed entity declares its class
  `V1`, `V2`, `V3` or `V4` in its definition; a missing class is a build
  error (CI check over Rust models and DocType definition files).
* A field's class is at least its DocType's class; a document's effective
  class is the highest of its fields.
* **V1 (open data):** zone N; may be served without sign-in where a bundle
  offers a public view, e.g. public entries of the service catalog API
  (SVC-02) [D].
* **V2 (intranet):** zone N; only for signed-in users. The default class of
  a new DocType or field is V2, so nothing becomes public by omission [D].
* **V3:** zone V3 only. The N build refuses to load a V3 definition; a V3
  custom field cannot be added to a DocType in zone N.
* **V4:** not processed. The engine refuses any DocType or field declared V4
  in both zones. Content cannot be classified by software reliably, so a
  user can mark any artifact "möglicherweise V4": it is hidden at once for
  everyone except a review role, which deletes it or lowers the class; the
  action is audited. No V4 support beyond that until the owner names the
  "Maßnahmen".
* Deterministic tests: one per rule above (missing class, V3 in N, V4
  definition, field class below DocType class, flag hides the artifact).

# Design [D]

Decided by Claude under the owner's delegation (16:49 UTC); overridable.

1. **Two deployments of one code base:** zone N (normal) and zone V3
   (shielded). Each has its own PostgreSQL, its own queue, its own file
   store, its own search index, its own secrets.
2. **Build separation:** V3 bundles are compiled only into the V3 build
   (cargo feature `zone-v3`). The N binary does not contain their code,
   DocTypes or migrations. A CI check fails if the N build's dependency tree
   contains a V3 crate.
3. **One-way data flow:** V3 reads from N through N's normal API with a
   read-only service account. N never calls V3 and holds no V3 address or
   credential. V3 data never leaves the V3 zone.
4. **Network:** V3 runs in its own network segment; ingress only from the
   allowed IP ranges (SEC-03); egress only to the N API and to the zone's
   own SMTP relay; N's network cannot reach V3.
5. **Sign-in:** the same identity provider for both, so the switch needs no
   new login; V3 additionally checks the IP range and its own role
   assignment, and asks for a second factor once per session.
6. **Smooth switch (SEC-04):** the same shell, navigation and look in both;
   N shows a static menu entry "Personalbereich" to users who hold the role
   flag in N; V3 pages embed N artifacts (work items, teams) read from N;
   links from V3 back to N open N directly.
7. **What stays in each zone:**

| Data | Zone | Reason |
|---|---|---|
| personnel, skills (ratings per person), training (per person), absences, working time, capacity details (KAP-07) | V3 | personal data of staff [D]; SEC-05 may extend it |
| capacity commitment "zugesagt / nicht zugesagt" (KAP-06), WIP limit per team (KAP-03) | produced in V3, released to N | see release path below |
| everything else, including facilities and the phone directory | N | class V2 by default, V1 only where declared [D]; not personnel files; the phone directory holds work numbers only (V2) |
| data of class V4 | none | refused (SEC-06) |

8. **Release path V3 → N** (the only way data leaves V3): a person with the
   release role confirms a named, non-personal value (a commitment flag, a
   team WIP limit for teams of at least 5 people [D, against
   re-identification]), the release is audited, and N receives it through
   N's normal API as an ordinary write by a technical account. No automatic
   flow, no bulk export.
9. **Inside V3, per bundle:**
   * AI and MCP: no external LLM (uniGPT is outside the zone); MCP of V3 is
     reachable only from inside the zone; off by default.
     The rule protects real V3 data: an agent may drive a V3 test
     environment that holds only synthetic data [D].
   * Mail: V3 sends only through its own relay, only to addresses of the
     organisation, only templates without free personal fields [D].
   * GitLab: V3 does not write to GitLab.
   * Search, exports, attachments, logs: stay in V3; logs carry IDs, not
     contents.
   * DocTypes: V3 has its own DocType engine instance; a DocType cannot be
     moved between zones by configuration, only by a code change.

# Red-team: "barely notice" against "no leak by operating error"

| # | Leak path | Answer |
|---|---|---|
| Z1 | Users do not notice they are in V3 and copy or forward data into N (chat, ticket, mail) | Not preventable by software. A permanent zone band in V3 (colour and the word "V3") is shown; the user notices *where* they are, not a *barrier*. This deviates from "merkt es im Grunde nicht" on purpose [D] |
| Z2 | An N page renders V3 data because a link resolver fetches it | N has no route to V3; badges for V3 IDs do not exist in N |
| Z3 | A misconfigured feature switch turns a V3 bundle on in N | The code is not in the N binary (build separation) |
| Z4 | Shared database or backup | Separate servers and backups; restore tests per zone |
| Z5 | Operator error in firewall rules | Default deny in both directions; a smoke test from N's network must fail to reach V3 |
| Z6 | The AI driver or an agent with N credentials | Test and agent credentials are per zone; V3 test data is synthetic |
| Z7 | Small-team aggregates re-identify a person | Release only for teams of 5 or more [D]; releases are audited |
| Z8 | Screenshots, printing, photos | Out of reach of software; covered by policy, not by the platform |

# Consequences for the rest of the bundle

* Bundles personnel, skills, training and capacity are V3 bundles.
  Capacity reads work-item throughput from N through the API.
* Board (KAP-03) and approvals in N receive only released values.
* Q11 and C16 change: personnel data is not "in the platform" but in the
  V3 zone.
