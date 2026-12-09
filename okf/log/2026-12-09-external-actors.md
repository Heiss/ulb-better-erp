---
type: log-entry
date: 2026-12-09T22:15
kind: Decision and code
issues: [207]
---

Decided by Claude under owner delegation: external actor names (GitLab) in
the history follow RCH-02. A bundle links an external person to an account
(`events::log::identities::link`, table `external_identities`); linked
names are shown as the account under the account rule. Unlinked names are
shown only to viewers of the persons of the artifact's owning unit
(`owners::OwnedType`, `ORG` registered), without one only at the root.
Details: `okf/architecture/roles.md`, "External actors in the history".
