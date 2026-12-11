---
type: log-entry
date: 2026-12-11T10:00
kind: Code
issues: [17]
---

Closing package of bundle `gitlab-sync` (#17): slices #18, #19, #20 (and
#287) merged. The page maps each shared acceptance criterion to the tests
that hold it (switch and REST/MCP parity are generic over every bundle,
abuse rows G1-G15). New test `the_refreshes_run_while_the_bundle_is_on`:
the delivery refresh jobs ask GitLab nothing while the bundle is off.
Finding: `cargo xtask abuse-tests` checked only pages that have an abuse
section, so a bundle without its page or without the section passed; it
now requires `okf/architecture/<key>.md` with `# Abuse potential` for
every bundle crate. See [gitlab-sync](/architecture/gitlab-sync.md).
