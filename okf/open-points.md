---
type: Open Questions
title: Open points
description: The questions that block, each with options and the recommendation; the work proceeds on the recommendation until the owner answers.
tags: [open, owner]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
---

# A. To decide by the owner

| ID | Topic | Options (recommended first) | Working state |
|---|---|---|---|
| Q1 | GitLab as store of work items (C2) | (a) GitLab stays system of record, platform keeps a webhook-fed read model; (b) platform owns tickets and work items, links to GitLab issues/MRs; (c) platform owns everything, GitLab only for code | (a) |
| Q2 | Database (C3) | (a) PostgreSQL, SQLite only for dev mode (PostgreSQL is the default of Laravel for Rust, SQLite and MySQL are features); (b) SQLite only, one instance; (c) both supported in production | (a) |
| Q3 | "Wie Stalwart" (C4) | (a) platform is a client of a function mailbox (SMTP out, IMAP/Exchange in), Stalwart as test mail server; (b) Stalwart runs next to the platform as its mail and calendar server for users; (c) platform speaks Exchange protocols itself | (a) |
| Q4 | Load target (G3) | (a) 2,000 concurrent sessions, p95 read < 300 ms, write < 1 s; (b) 5,000; (c) 500; (d) other numbers | (a) |
| Q5 | Web client (C1) | Decided [E] (owner, 2026-12-08): Laravel for Rust for backend and client, beta accepted; client Inertia + React + TypeScript as its default [V] | settled |
| Q6 | "SAP" (S1) | (a) only people capacity planning (module 12); (b) also time tracking; (c) also HR master data | (a) |

# B. Taken from the requirements file, still open

The open questions of section 18 of the requirements file stay open; they
block single bundles, not the start. The ones that block the first slice:

| ID | Question | Blocks |
|---|---|---|
| R1 | One space per service or per team (BRD-05, CHT-08) | spaces, wiki |
| R2 | Merged cells horizontal, vertical or both (BRD-01) | board |
| R3 | Ticket backend: own, GitLab Service Desk or Zammad (TKT-01) | tickets; with Q1 (a) and Q3 (a) the recommendation is own tickets in the platform |
