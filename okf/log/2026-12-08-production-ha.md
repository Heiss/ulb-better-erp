---
type: log-entry
date: 2026-12-08T17:31
kind: Decision
issues: []
---

The owner scoped the 16 GB / 4 core limit to the minimal and demo setup and
moved the 2,000 users to an HA production setup with Compose files and Helm
charts (17:16 UTC, DEP-08). Load test split into a 200-user smoke on the
minimal setup and the full 2,000-user run on a production-like layout.
