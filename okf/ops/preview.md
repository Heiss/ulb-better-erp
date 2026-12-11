---
type: Process
title: Preview of the current state
description: How the owner sees main - the clickable preview (recorded client as an artifact), the image ghcr.io/...:main after every green main, and a preview server that follows it.
tags: [ops, preview, demo, ghcr, release]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T12:00:00Z }
sources:
  - id: owner
    resource: project chat, 2026-12-10 11:33 UTC
    title: "Owner wants to see and click through the current state: a release after larger features for his server, or preferably a preview a thread rolls out, filled with demo data."
---

# Why [E]

The owner cannot see where design and features stand. He wants to click
through the current state with demo data, either as a preview a thread
builds or on one of his servers that updates itself.

# Clickable preview (artifact) [D]

* A thread container is not reachable from outside and tunnels are blocked
  by its network policy, so the preview is a **recording**: the real client
  bundle of the commit, and every Inertia answer of a running demo instance
  recorded per account. `tools/preview/shim.js` answers the client's
  requests from that recording; nothing is saved. A bar at the bottom names
  the commit and switches the account (each role sees its own pages).
* Build it: start the instance with demo data (`ulb demo:seed
  --password-file F`), then
  `tools/preview/make.sh http://localhost:8000 OUT F 'email=label' ...`.
  The result (`index.html`, `data.js`, `shim.js`, `build/`) is published as
  the artifact "ULB-BETTER-ERP Vorschau"; a thread republishes the same
  artifact, so the owner's link stays.
* What it cannot show: anything that writes (forms answer "nothing is
  saved"), searches that were not recorded (the page shows the new query
  over a recorded answer), live chat. For those, the preview server below.
* Uses `playwright` from the environment (the thread containers have it).

# Quick switch between demo accounts [D]

* Owner 2026-12-10: for looking around, a quick switch between the roles,
  without the identity provider. `POST /demo/switch` (`account`) signs in
  as any local account that may sign in; the shared prop `demoAccounts`
  lists them (at most 50, oldest first) for "Demo: Ansicht als" in the
  navigation and "Demo-Konten" on the login page.
* Exists only where local accounts are on and allowed
  (`AUTH_LOCAL_ACCOUNTS=true` with `APP_ENV` local, testing or demo;
  `src/identity/demo_switch.rs`); production refuses to start with local
  accounts, so the rule holds twice. Elsewhere the route answers `404`
  and the prop is empty. Tests: `tests/demo_switch.rs`, the unit test of
  `enabled` over every other environment name.
* Anyone who reaches a demo instance can act as its administrator. That is
  the point of a demo; it holds demo data only.

# Image of main [D]

* `.github/workflows/preview.yml`: after every green CI push run on `main`,
  the image of exactly that commit goes to
  `ghcr.io/ulb-better-erp/ulb-better-erp:sha-<commit>`, and `:main` moves to
  it unless `main` has moved on (a late run never moves `:main` back).
  The job checks out `main` itself, never a ref from the event (CodeQL
  "checkout of untrusted code", found 2026-12-10), and builds nothing when
  that run's commit is no longer the head of `main`. Token: the workflow's own `GITHUB_TOKEN` with `packages: write`; no
  release app needed.
* Release tags stay the release's: only `release.yml` writes `<version>`
  and `:latest` ([release](/ops/release.md)). The test
  `only_the_release_workflow_pushes_release_tags`
  (`crates/xtask/tests/workflows.rs`) reads every workflow and fails
  on a `latest` or version tag outside `release.yml`, so a host that runs
  `:latest` never gets an unreleased main by accident.

# Preview server that follows main [D]

* `deploy/preview/update.sh` with `ulb-preview.service` and
  `ulb-preview.timer` (every 5 minutes). On the host: a clone of the
  repository in `/opt/ulb-preview`, Docker with Compose, optionally
  `/etc/ulb-preview.env` (from `settings.env.example`: `APP_URL`,
  `ULB_PORT`).
* Each run: fetch `main`; if the image `sha-<commit>` exists, check out
  exactly that commit and `docker compose --env-file demo.env [--env-file
  /etc/ulb-preview.env] up -d --no-build --pull always` with
  `ULB_IMAGE=...:sha-<commit>`. Compose file and image always come from the
  same commit; migrations run in the job `migrate`, demo data in `seed`.
  Without an image yet (CI still running) it waits for the next tick.
* Set up once:

  ```sh
  git clone https://github.com/ulb-better-erp/ulb-better-erp /opt/ulb-preview
  cp /opt/ulb-preview/deploy/preview/ulb-preview.* /etc/systemd/system/
  systemctl daemon-reload && systemctl enable --now ulb-preview.timer
  ```

* The package on ghcr.io must be readable by the host: public, or a
  `docker login ghcr.io` with a token that may read packages.
* Demo data only, never real data: the preview runs `APP_ENV=demo` with
  local accounts ([Docker and Compose](/ops/docker.md)).
