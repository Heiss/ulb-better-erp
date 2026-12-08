---
type: Decision
title: Decisions on partly open requirements, per slice
description: How the issues decide the requirements the file marks as partly open; decided by Claude under the owner's delegation.
tags: [requirements, backlog, decisions]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
---

# Decisions **[D]**

Decided by Claude under the owner's delegation (2026-12-08 16:49 UTC:
"Auch entscheidest du die Fragen die offen sind"); the owner can override
any line. Where a line says "prototype assumption", it takes the default of
section 19 of the requirements file. Each issue that builds the requirement
repeats its line in the issue text and in its "Geklärt" comment.

| Requirement | Decision |
|---|---|
| ANF-06 | RACI for requirements and services, DACI for decision points (prototype assumption). |
| ANF-10 | A Penpot link stores the design URL, shows its title and a preview image; no sync of Penpot content. |
| AUT-02 | Triggering a GitLab CI workflow is a permission of a role, default: team member (conflict C13). |
| AUT-12 | The up-front confirmation holds only while the run has no deviation (prototype assumption). |
| BRD-01 | Merged cells both horizontal and vertical (open point R2). |
| BRD-04 | Dense board as design R1B with the WIP limit in the column header; nothing more is derived from the cut-off comment. |
| BRD-05 | One space per team, services as sections inside it (open point R1). |
| CHT-06 | Two-way link between work item and wiki page, files live only in the files store, one level deep. |
| CHT-08 | The wiki lives in the team space (follows R1). |
| FLV-07 | Progress of a measure = done work items of all its epics / all work items (prototype assumption), no weighting yet. |
| KAD-09 | The estimate is statistical (Monte Carlo over team throughput), hints from other teams are AI suggestions the moderator accepts or drops. |
| KPI-02 | Metrics visible to the department head only by default; widening is a setting per service. |
| STK-04 | Stages in plain text: Eingereicht, Freigegeben, In Umsetzung, Auf Test, Live, derived from section -> work item -> MR -> deployment (prototype assumption). |
| STR-03 | Strategy by the directorate with the divisions; measures and initiatives between divisions and department heads, as the owner described. |
| SVC-05 | Appointments go through the Exchange client of mail-gateway (open point Q7); no Stalwart. |
| TKT-01 | Own ticket store in the platform (open point R3). |
| TKT-08 | Flows and SLAs live in one central catalog; editing them is a role the service team can hold (conflict C11). |
| TKT-12 | An emergency work item lands in the lane 'Dringend' of the team board (prototype assumption). |
| WI-05 | Link types as in GitLab: blocks, is blocked by, relates to; a blocked card shows a hint on the board (prototype assumption). |
| WI-09 | Work across teams becomes one measure with one work item per team (prototype assumption, same direction as TKT-09). |

# Not built as issues

* GRD-02 (SQLite) and GRD-05 (TypeScript) are replaced by PostgreSQL and
  Rust (owner, 2026-12-08); GRD-12 (no costs) is a constraint on
  personnel and capacity, not a slice; FLV-12 is done (method chosen);
  VOR-01 to VOR-04 concern the concept phase.
