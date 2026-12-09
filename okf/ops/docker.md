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
  (`APP_KEY`, `DATABASE_URL`, `REDIS_URL`, `OIDC_CLIENT_SECRET`); a new secret setting is added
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

# Compose, single host (DEP-01, DEP-05, DEP-06, DEP-07)

* **[D]** `compose.yaml` at the root, project name `ulb`:
  `docker compose up -d` starts the minimal setup ready to use,
  `docker compose --env-file demo.env up -d` the demo instance (Compose
  has no `--env`; `--env-file` is the nearest, DEP-06). `demo.env` sets
  `COMPOSE_PROFILES=demo` (adds the seed job), `APP_ENV=demo` and
  `AUTH_LOCAL_ACCOUNTS=true`; the app refuses local accounts outside
  local, testing and demo (sign-in work). With `--env-file`, Compose does
  not read `.env`.
* **[D]** Services, in start order: `secrets` (`ulb secrets:init`, no
  network), `db` (PostgreSQL 18), `migrate` (`ulb migrate --force`), `app`
  (`ulb serve`, port `${ULB_PORT:-8000}`), `worker` (`ulb queue:work`), and
  in the demo profile `seed` (`ulb db:seed --force`). One-shot jobs end
  with exit code 0; `app` and `worker` wait for `migrate`.
* **[D]** Only what the code uses today runs. The mail stand-in and the
  reverse proxy of [deployment](/ops/deployment.md) join when the mail
  bundle and TLS need them; zone V3 joins as a profile `v3` with its own
  network and database once the first V3 bundle exists. The default
  network is named `ulb-zone-n` for that reason.
* **[D]** Settings: environment variables or a `.env` file next to
  `compose.yaml`: `ULB_IMAGE` (default `ulb-better-erp:local`, built from
  the `Dockerfile` on first `up`), `ULB_PORT`, `APP_ENV` (default
  `production`), `APP_URL`, `LOG_LEVEL`, `MAIL_MAILER`,
  `AUTH_LOCAL_ACCOUNTS` (default `false`), and passed through only when
  set: `OIDC_AUTHORIZE_URL`, `OIDC_TOKEN_URL`, `OIDC_USERINFO_URL`,
  `OIDC_CLIENT_ID`. The OIDC client secret goes as a file
  (`OIDC_CLIENT_SECRET_FILE`); wiring it into the `secrets` volume is open. Secrets are files in the named
  volume `secrets`, written once by the `secrets` job and mounted read-only (`APP_KEY_FILE`,
  `DATABASE_URL_FILE`, `POSTGRES_PASSWORD_FILE`); they never appear in
  the Compose file, the environment of `docker inspect` or the logs. A
  named volume instead of a host directory: Docker keeps it readable for
  root only, and `up` needs no file prepared beforehand.
* **[D]** With `APP_ENV=production` the start (every `ulb` command)
  stops when the session cookie would not be `Secure` and the host of
  `APP_URL` is not `localhost`, `127.0.0.1` or `::1` (#204): set `APP_URL`
  to the `https://` address, or `SESSION_SECURE_COOKIE=true` behind a
  TLS proxy. `docker compose up` with its loopback default still starts.
  Rule: `ulb_core::secure_cookie`. Only `production`, as #204 asks;
  `staging` and other names are not checked yet.
* **[D]** Hardening of our containers: read-only root file system,
  `tmpfs` for `storage/framework` and `storage/logs`, all capabilities
  dropped, `no-new-privileges`.
* **[D]** Memory limits per service (app 512 MB, worker 256 MB, db 1 GB,
  one-shot jobs 64 to 128 MB; together 2.06 GB). Budget in `budgets.json`
  `compose_memory_limit_bytes` = 8 GiB, the demo target of
  [deployment](/ops/deployment.md) under the 16 GB ceiling [E]. Measured
  2026-12-08 after the demo seed: app 23 MB, worker 17 MB, db 44 MB.
* **[D]** The demo seed runs on every demo `up`, so every seeder record is
  found or created (`first_or_create`); found 2026-12-08 when a second
  `up` failed on the unique e-mail index, test `tests/seeders.rs`.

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
* `cargo xtask compose-limits`: every service of the demo configuration
  has a memory limit, and the sum stays within the budget.
* Compose smoke on the built image: minimal `up`, then demo `up` twice on
  the same volumes; `cargo xtask compose-state` until every container is
  running and healthy or exited with code 0, `/up` answers 200, memory per
  container is printed.

# Security scans and SBOM (DEP-02)

* **[D]** The binary is built with `cargo auditable`, which embeds the
  dependency list; without it Trivy and the SBOM see no Rust crate in a
  `scratch` image (checked 2026-12-08: 0 targets before, 341 crates after).
* **[D]** Trivy (CLI image pinned by digest, no third-party action) in the
  job "Image":
  * image: vulnerabilities and secrets, HIGH and CRITICAL with a fix fail;
  * repository: `Cargo.lock`, `package-lock.json`, the `Dockerfile`
    (misconfiguration) and secrets, same threshold.
* **[D]** SBOM: CycloneDX from the image, uploaded as artifact `sbom`
  (30 days); the job fails when it lists fewer than 100 Rust crates. The
  release workflow (#112) attaches it to each release.
* Also in CI, unchanged: `cargo deny check advisories bans sources`,
  `npm audit --audit-level=high`, gitleaks, CodeQL (`security-extended`).
* **[U]** Image signing with cosign follows with the release workflow.

# Open

* **[U]** Image build time in CI: the Rust build runs inside Docker without
  a dependency cache layer; measure, then decide on cargo-chef or cache
  mounts.
* **[U]** `aarch64` image: not built yet.
* **[U]** Playwright against the container instead of the debug build, and
  peak memory under load as a budget, follow with the load test.
* Production layout (multi-host Compose, Helm chart, HA PostgreSQL) is a
  later pull request.
