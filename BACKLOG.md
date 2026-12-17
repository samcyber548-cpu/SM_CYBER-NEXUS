# SM_CYBER SENTINEL Development Backlog

## P0 - Produksi minimum

- [x] Event schema standar dan event ID.
- [x] Telegram host/chat verification.
- [x] Telegram admin allowlist berbasis user ID.
- [x] Event deduplication.
- [x] Retensi tujuh hari JSONL.
- [x] Nginx JSON parser.
- [x] Cloudflare trusted proxy CIDR.
- [x] SSH login parser.
- [x] Journal administrative activity parser.
- [x] Secret permission dan non-root systemd.
- [ ] Auditd rule deployment dan parser auditd nyata.
- [ ] Fail2ban integration.
- [ ] Reconnect and collector health test.
- [ ] Log rotation integration test.
- [ ] Systemd deployment test pada VPS bersih.

## P1 - Event store dan observability

- [x] PostgreSQL event store dan migration.
- [x] Website traffic summary.
- [x] API/AI health probes.
- [x] Collector alert and Telegram report.
- [x] Dashboard Next.js shell dengan auth/role.
- [ ] API and AI usage metadata collector.
- [ ] Website visitor session analytics.
- [ ] Alert rules yang dapat dikonfigurasi.
- [ ] Hourly/daily Telegram reports.
- [ ] Event search/filter dashboard.
- [ ] Incident status and investigation workflow.
- [ ] Database backup verification.

## P2 - Advanced

- [ ] GeoIP and ASN enrichment.
- [ ] Incident correlation.
- [ ] Prometheus and Grafana.
- [ ] Backup center and recovery.
- [ ] AI-assisted event analysis.
- [ ] Multi-website monitoring.
- [ ] Multi-host management.
- [ ] Dashboard RBAC database-backed.
- [ ] Secret rotation automation.
