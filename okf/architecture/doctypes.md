---
type: Architecture
title: DocType engine
description: What a user-adaptable DocType engine (ERP-07) means for the small core, the Laravel for Rust packages, the database, tests and upgrades; red-team and proposal.
tags: [architecture, doctypes, metadata, red-team]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
---

# Proposal **[V]**

* A bundle `doctype-engine` (not the core): metadata of DocTypes, generic
  storage, generic API, generic MCP tools, generic React form and list,
  field-level permissions, naming, versioning (via core events), workflow
  hooks (via the automation bundle).
* **Standard DocTypes** ship with their bundle as definition files (data,
  not Rust structs), loaded by the bundle's service provider and versioned
  in git.
* **Customization by the department** as overlays, as in Frappe: custom
  fields, property overrides and custom DocTypes are rows of metadata. An
  upgrade of a standard definition never overwrites an overlay.
* **Storage:** typed columns for the fields a standard DocType declares as
  indexed; all other values, and every custom field, in one `jsonb` column
  with GIN index. No DDL at run time.
* ERP-02 to ERP-06 are DocType bundles: mostly definitions plus a few
  hooks. Flow-heavy bundles (work items, board, chat, tickets) stay typed
  Rust and accept custom fields through the same overlay (Q8).

# Red-team

| # | Risk | Where it hits | Answer |
|---|---|---|---|
| D1 | A DocType engine is a second framework inside the framework; in the core it would make the core large | "small core" [E] | Keep it a bundle that the ERP bundles depend on; the core keeps only references, roles, events |
| D2 | Laravel for Rust models and migrations are compile-time; user DocTypes exist only at run time | package layout | Generic `Document` model over `jsonb`; migrations only for the engine's own tables and for indexed standard fields |
| D3 | Runtime DDL (Frappe makes a table per DocType) would bypass the append-only migration gate of the reference setup | migrations gate | No runtime DDL; `jsonb` for custom data |
| D4 | Generic React forms cannot cover the board, the flow map or chat | UX-01 "so einfach wie Businessmap" | Generic UI only for DocType bundles; typed pages elsewhere |
| D5 | User-made DocTypes are not covered by tests | mutation and e2e gates | Test the engine: property tests over generated DocType definitions (fixed seed), one e2e per field type; definitions of standard DocTypes get contract tests |
| D6 | Field-level rights on personnel data | G1 staff council, RCH-02, KAP-07, SEC-01..04 | Personnel data lives only in the V3 zone with its own engine instance ([Zones](/architecture/zones.md)); field-level rights stay for data inside a zone |
| D7 | Generic queries on `jsonb` are slower under thousands of users | S10 | Metadata cached per instance; declared indexed fields as columns; load test covers a DocType list |
| D8 | Customizations made in the browser drift from git | reproducible test environments | Export and import of overlays as files; the test environment loads them from the repository |
| D9 | Validation scripts in DocTypes (Frappe uses Python server scripts) | AUT-06 JavaScript [E], AUT-07 sandbox | Hooks in JavaScript through the automation sandbox, approved per AUT-09 |
| D10 | Overlap with the provider list conflicts of Laravel for Rust | merge conflicts | DocType definitions are data files per bundle; no shared registration file |
