---
type: log-entry
date: 2026-12-09T09:30
kind: Update
recurring: security-audit
issues: [204, 205]
---

Security audit of main at 59bf229 (first run, everything merged so far).

Checked: sign-in, OIDC linking, throttles, sessions and CSRF (framework
`PreventRequestForgery` on the web group, which also holds `/api` commands
and `/mcp`); rights checks of org, roles, spaces, references and event log
over REST and MCP; zone V3 network filter and second factor; information
classes; `NAME_FILE` secrets and `secrets:init`; Dockerfile, `.dockerignore`
and compose hardening; `cargo audit` (449 crates) and `npm audit` (app and
e2e): no advisories. The UI bridge of open PR 195/203 is built only with
`VITE_TEST_ENV=1`, and CI fails a release bundle that contains `__ulbUi`.

Findings:

* Fixed: `org.members.store` and `org.members.destroy` checked the input
  (`exists(User::id)`) or loaded the account before the caller's rights, so a
  caller without rights told known from unknown account ids (422/404 vs 403).
  Rights now come first; test `member_commands_do_not_reveal_whether_an_account_exists`.
* #204: session cookie not `Secure` in production when `APP_URL` is `http`.
* #205: the per-space bundle switch reads only `space_id` from the input;
  commands on objects by id would bypass it (latent, no bundle commands yet).
* Known, tracked in #160: without trusted proxies `request.ip()` is the
  proxy's address, which weakens the zone V3 network filter and turns the
  per-IP sign-in limit into one shared limit.
* Accepted: the per-address sign-in limit (20 an hour) lets anyone lock a
  known address out for an hour; local passwords exist only in test and demo.
* Not checked: open CodeQL and Trivy alerts; the session's GitHub access
  gets 403 on code scanning. Main's CodeQL, Image (Trivy) and "Secrets and
  dependencies" checks are green.
