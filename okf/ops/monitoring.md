---
type: Policy
title: Monitoring - metrics, logs, alerts
description: Prometheus metrics at /metrics behind a bearer token, JSON log lines, shipped alert rules, and the tests that keep them in step (#269).
tags: [ops, monitoring, prometheus, logs, alerts]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T17:40:00Z }
---

# Rules

* **[V]** Neutral formats, because the owner has not named a monitoring
  system: Prometheus text format for metrics, JSON lines for logs. Any
  collector that reads these (Prometheus, VictoriaMetrics, Grafana Agent,
  Zabbix with its Prometheus item, Loki, Elastic) fits.
* **[V]** `GET /metrics` (`src/http/metrics.rs`) answers only with
  `Authorization: Bearer <METRICS_TOKEN>`; without a configured token, and
  for every other request, it answers the plain `404` of an unknown page.
  The token comes from `METRICS_TOKEN_FILE` (`METRICS_TOKEN_PATH` in
  [production](/ops/production.md)); Prometheus sends it with
  `authorization: { credentials_file: ... }`.
* **[V]** Metrics: `ulb_build_info`, `ulb_outbox_entries{kind,status}` for
  every registered outbox kind (zero included), `ulb_outbox_oldest_due_seconds`,
  `ulb_queue_jobs`, `ulb_queue_oldest_seconds`, `ulb_queue_failed_jobs`,
  `ulb_bundle_on{bundle}` (dependencies included, #268), and per process
  `ulb_http_requests_total{class}` and the histogram
  `ulb_http_request_duration_seconds` (global middleware
  `count_requests`). Database values are read on each scrape.
* **[V]** Logs: `LOG_FORMAT=json` in production (compose.production.yaml
  default and template), the framework's `text` elsewhere; the framework writes one JSON object per line to stderr.
* **[V]** Alert rules ship as `deploy/prometheus/alerts.yml`: platform
  down, failed or stuck outbox entries (mail not sent), stuck or failed
  jobs, more than 5 % server errors, p95 above 1 s.
* **[U]** Open: which system the library runs, a readiness endpoint
  beside `/up`, a test that no secret setting appears in a log line.

# Checks

| Rule | Check |
|---|---|
| Endpoint off without token, `404` without the right bearer | `without_a_token_the_endpoint_does_not_exist`, `only_the_scraper_with_the_token_gets_metrics`, unit test `only_the_configured_bearer_token_passes` |
| Every registered outbox kind and bundle is reported | `every_outbox_kind_and_bundle_is_reported` (walks the registries) |
| The alert rules name only metrics that exist | `every_metric_of_the_alert_rules_exists` |
| Valid text format (HELP and TYPE for every family, escaped labels) | `the_text_format_has_help_type_and_escaped_labels` |
| Production: metrics with the token over TLS, the app starts with `LOG_FORMAT=json` | CI step "Production smoke" |
