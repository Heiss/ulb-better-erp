---
type: log-entry
date: 2026-12-10T12:10
kind: Fix
issues: [276]
---

A space switch no longer reveals a hidden space: `registry::execute`
refused a command with `403` "bundle `x` is switched off" before the
command checked visibility, while an unknown space answered `404`. Now the
refusal asks `spaces::require_visible` first, so a caller who does not see
the space gets the `404` of an unknown space [V]. The check runs only when
the switch refuses. Generic test over every command in a space, of every
bundle, on both doors: `a_hidden_space_answers_like_an_unknown_one`.
