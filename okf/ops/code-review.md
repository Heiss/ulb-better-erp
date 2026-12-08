---
type: Policy
title: Code review
description: How a pull request is reviewed before it is marked ready - the mattpocock/skills code-review skill, the standards it checks against, and findings caught by tests first.
tags: [review, skills, quality]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: mp-skills
    resource: https://github.com/mattpocock/skills/tree/9169c92
    title: mattpocock/skills (MIT), checked 2026-12-08
---

# Decisions

* **[E]** Use the skills of mattpocock/skills for code reviews and related
  work (owner, project goal 2026-12-08).
* **[V]** Review skill: `skills/engineering/code-review` at 9169c92. It
  reviews the diff since a fixed point (here: the merge base with
  `origin/main`) on two axes in parallel sub-agents:
  * **Standards**: this repository's documented rules: `AGENTS.md`,
    [How we work](/ops/workflow.md), [Laravel for Rust](/ops/laravel.md),
    [Layout and bundles](/ops/bundles.md), [CI](/ops/ci.md);
  * **Spec**: the issue the PR closes, with its `Geklärt` decisions and
    acceptance criteria.
* **[V]** Related skills used in the loop: `engineering/tdd` (tests first),
  `engineering/diagnosing-bugs` (red CI, bugs), `productivity/grill-me`
  (clarifying an issue with the owner), `engineering/to-tickets`
  (splitting a spec into issues).
* **[V]** The skills are not copied into the repository; a session installs
  them from the pinned commit. The skill expects an issue tracker set up by
  `setup-matt-pocock-skills`; the tracker is GitHub issues of this
  repository.
* **[V]** Every finding is first caught by a failing deterministic test or
  gate, then fixed. Security findings and "Critical" block the merge; every
  other finding gets an answer in the PR before the merge.
