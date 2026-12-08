---
type: log-entry
date: 2026-12-08T18:00
kind: Decision and code
issues: [109]
---

Scratch image with the static binary `ulb` as entry point and `serve` as
default command (owner, 2026-12-08). Secrets as `NAME_FILE` for an allow-list
of settings [D], after a host variable `PIP_CONFIG_FILE` stopped the start.
CI job "Image": hadolint, build, `cargo xtask image-check` with a size budget,
no shell in the image.
