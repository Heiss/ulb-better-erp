---
type: Policy
title: Container image and Compose
description: How the scratch image is built and checked, the own CLI as entry point, NAME_FILE secrets, and the single-host Compose setup.
tags: [ops, docker, scratch, compose, secrets]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T18:00:00Z }
sources:
  - id: owner
    title: Owner messages of 2026-12-08, 17:13 to 17:19 UTC (DEP-01 to DEP-09 in /ops/deployment.md)
---

# Image (DEP-03, DEP-04)

* **[E]** Final stage `FROM scratch`, as small and fast as possible.
* **[D]** The cargo binary keeps the package name `ulb-better-erp`
  (`target/*/ulb-better-erp`, used by the E2E job and its helpers); only
  the image installs it as `/ulb`. Renaming the cargo binary broke E2E
  setups of parallel pull requests twice (2026-12-08).
* **[D]** Content: one static binary `/ulb` (`x86_64-unknown-linux-musl`,
  release profile with `strip = true`), CA certificates, time zone data,
  the built client assets in `/app/public`, the views, an empty
  `/app/storage` and `/run/ulb-secrets`, both owned by user `65532:65532`.
  No shell, no package manager. Measured 2026-12-08: 78.8 MB before strip,
  59.1 MB after (unpacked); 16.9 MB as `Size` of `docker image inspect` on
  the GitHub runner, whose containerd image store reports the compressed
  content. The budget refers to that runner value.
* **[E]** Entry point is the own CLI: `ENTRYPOINT ["/ulb"]`, default
  `CMD ["serve"]`; every framework and own command runs the same way
  (`docker run IMAGE migrate --force`, `... secrets:init`, `... list`).
* **[D]** `ulb healthcheck` asks `/up` of the running server (no curl in
  `scratch`); it is the image's `HEALTHCHECK`.
* **[D]** Build stages: `node:24-alpine` for the client, `alpine` for time
  zone data, `rust:1.99-alpine` for the binary; a build fails when `ldd`
  shows a shared library. Base images are pinned by digest through
  Renovate.

# Secrets as files

* **[D]** A setting `NAME` can come from a file: `NAME_FILE=/path` sets
  `NAME` to the file content without one trailing line break. The binary
  resolves this before the framework reads its configuration, because the
  image has no shell to do it.
* **[D]** Only the names in `SECRET_NAMES` of `crates/core/src/env_files.rs`
  (`APP_KEY`, `DATABASE_URL`, `REDIS_URL`); a new secret setting is added
  there with a test. Reason: other `*_FILE` variables belong to other
  programs (`SSL_CERT_FILE` of the image, `PIP_CONFIG_FILE` of a host) and
  stopped the start when every `*_FILE` was read (found 2026-12-08, test
  `file_variables_of_other_programs_are_left_alone`).
* **[D]** `NAME` and `NAME_FILE` both set, or an unreadable file, stops
  the start with an error naming the variable, never the value.
* **[D]** `ulb secrets:init --dir DIR` writes the missing secret files of a
  single host (application key, database password, database URL), mode
  0444 because the PostgreSQL image reads them as another user; it never
  overwrites and refuses when only one of password and URL exists.

# Checks in CI (job "Image")

* hadolint on the `Dockerfile`, warnings fail.
* The image is built with Buildx (GitHub Actions cache).
* `cargo xtask image-check` on `docker image inspect`: entry point
  `["/ulb"]`, command `["serve"]`, health check through the CLI, user
  `65532:65532`, size at most `image_bytes` of `budgets.json` (24 MB
  [D]; measured on the runner 16.9 MB, then 18.4 MB after three feature
  bundles merged the same evening, so the budget leaves room for growth by
  features and catches a jump such as debug symbols or a shell). The budget
  is raised only with `owner-review`.
* `/bin/sh` must not start in the image; `ulb list` must answer;
  `ulb healthcheck` must fail without a server.

# Open

* **[U]** Image build time in CI: the Rust build runs inside Docker without
  a dependency cache layer; measure, then decide on cargo-chef or cache
  mounts.
* **[U]** `aarch64` image: not built yet.
