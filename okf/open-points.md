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
| Q1 | GitLab as store of work items (C2) | Decided [E] (owner, 2026-12-08): GitLab is the store; the platform edits through its decisions and actions | settled |
| Q2 | Database (C3) | Decided [E] (owner, 2026-12-08): PostgreSQL | settled |
| Q3 | "Wie Stalwart" (C4) | Decided [E] (owner, 2026-12-08): the platform speaks Exchange and SMTP itself; direction in Q7 | settled in part |
| Q4 | Load target (G3) | Decided [E] (owner, 2026-12-08 16:44): 2,000 concurrent users are conceivable; the software should fit very large and mid-sized companies. Latency targets stay [V]: p95 read < 300 ms, write < 1 s, chat < 1 s | settled in part |
| Q5 | Web client (C1) | Decided [E] (owner, 2026-12-08): Laravel for Rust for backend and client, beta accepted; client Inertia + React + TypeScript as its default [V] | settled |
| Q6 | "SAP" (S1) | Decided [E] (owner, 2026-12-08): configurable like ERPNext with DocTypes; personnel, training, skills, rooms and buildings, telephony ([ERP scope](/requirements/erp-scope.md)) | settled |
| Q7 | Exchange direction (C4) | (a) platform is a client of the ULB Exchange (EWS/Graph, SMTP out); (b) platform is a server Outlook connects to | (a) |
| Q8 | Which bundles store data as DocTypes | (a) ERP bundles 23-28 plus crm and the service core data set; flow bundles typed with custom fields; (b) everything on DocTypes like Frappe; (c) only ERP bundles 23-28 | (a) |
| Q9 | Rooms and buildings vs GRD-13 (C14) | (a) places with structure, capacity, booking, no inventory; (b) also equipment inventory; (c) full facility management | (a) |
| Q10 | "Telefon" (ERP-06) | (a) phone directory: numbers per person, room, team, with click-to-call links; (b) plus call log from the PBX (which PBX?); (c) plus softphone in the browser | (a) |
| Q12 | Institutes (C17) | Decided [E] (owner, 2026-12-08 16:40): "Beides. Eigene Nutzer arbeiten darin und zentral und dezentral werden die Daten bearbeitet." Open [U]: whether institutes must not see each other's data | settled in part |
| Q11 | ERPNext (C15) | (a) platform holds personnel data of the department, ERPNext import as a port; (b) ERPNext stays the HR system, platform imports only | (a) |

# B. Taken from the requirements file, still open

The open questions of section 18 of the requirements file stay open; they
block single bundles, not the start. The ones that block the first slice:

| ID | Question | Blocks |
|---|---|---|
| R1 | One space per service or per team (BRD-05, CHT-08) | spaces, wiki |
| R2 | Merged cells horizontal, vertical or both (BRD-01) | board |
| R3 | Ticket backend: own, GitLab Service Desk or Zammad (TKT-01) | tickets; with Q1 (a) and Q3 (a) the recommendation is own tickets in the platform |
