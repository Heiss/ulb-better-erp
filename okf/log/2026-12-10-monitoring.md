---
type: log-entry
date: 2026-12-10T17:40
kind: Code
issues: [269]
---

Monitoring in neutral formats (no system named by the owner): Prometheus
metrics at /metrics behind a bearer token (`METRICS_TOKEN_FILE`), JSON log
lines in production (`LOG_FORMAT=json`), alert rules in
deploy/prometheus/alerts.yml. Generic tests walk every registered outbox
kind and bundle and every metric the alert rules name. Page
okf/ops/monitoring.md.
