# SM_CYBER-NEXUS / SMCYBER AI

SMCYBER AI adalah proyek monitoring VPS, website, API, AI, dan
Telegram berbasis Rust. Dashboard Next.js disediakan sebagai antarmuka
operasional, sementara collector Rust tetap independen dari website utama.

## Cakupan saat ini

- Monitoring CPU, load average, RAM, swap, disk, jaringan, uptime, proses,
  dan status layanan.
- Event schema standar dengan `event_id`, timestamp, host, source, severity,
  actor, action, target, result, dan metadata.
- Deduplication event sebelum disimpan.
- JSONL fallback dan PostgreSQL event store pilihan.
- Retensi tujuh hari untuk JSONL maupun PostgreSQL.
- Parser Nginx JSON dengan trusted proxy/CIDR dan Cloudflare header.
- Parser SSH login berhasil/gagal serta ringkasan journal administratif.
- Health probe website, API, AI, dan PostgreSQL.
- Telegram allowlist berbasis Telegram user ID, bukan username.
- Perintah `/status`, `/server`, `/cpu`, `/ram`, `/disk`, `/network`,
  `/process`, `/services`, `/ssh`, `/audit`, `/website`, `/visitors`,
  `/traffic`, `/api`, `/ai`, `/database`, `/events`, `/report`, `/security`,
  `/alerts`, `/healthcheck`, `/uptime`, dan `/help`.
- Dashboard Next.js dengan login, role admin/viewer, event feed, API event,
  dan menu 19 modul.
- Unit `systemd` dengan akun non-root dan hardening dasar.

## Arsitektur

```text
SSH / Journald / AuditD / Nginx / API / AI / VPS
                    |
                    v
        Collector dan normalisasi Rust
                    |
              Event processor
        (schema, severity, deduplication)
                    |
          +---------+---------+
          |                   |
          v                   v
    JSONL fallback      PostgreSQL event store
          |                   |
          +---------+---------+
                    |
          +---------+---------+
          |                   |
          v                   v
       Telegram           Next.js dashboard
```

## Struktur proyek

```text
.
├── Cargo.toml
├── Cargo.lock
├── README.md
├── REQUIREMENTS.md
├── BACKLOG.md
├── requirements.txt
├── scripts/
│   ├── install-dependencies.sh
│   └── deploy-sentinel.sh
├── config/
│   ├── telegram-bot.env
│   ├── telegram-host.env
│   ├── sentinel.env
│   ├── dashboard.env
│   ├── nginx-sentinel.conf
│   ├── nginx-dashboard.conf
│   └── logrotate-sentinel.conf
├── migrations/
│   └── 001_events.sql
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── event.rs
│   ├── format.rs
│   ├── health.rs
│   ├── monitor.rs
│   ├── nginx.rs
│   ├── ssh.rs
│   ├── audit.rs
│   └── telegram.rs
├── dashboard/
│   ├── package.json
│   ├── app/
│   ├── components/
│   └── lib/
└── systemd/
    ├── sm-cyber-sentinel.service
    └── sm-cyber-dashboard.service
```

## Persyaratan

Lihat [REQUIREMENTS.md](REQUIREMENTS.md) untuk paket Linux, Rust, PostgreSQL,
Nginx, permission, dan langkah deployment.

## Instalasi semua dependensi

Manifest dependensi sistem ada di [requirements.txt](requirements.txt).
Jalankan satu skrip untuk memasang paket Linux, Rust, target ARM64, npm
dependencies, build collector, dan build dashboard:

```bash
chmod +x scripts/install-dependencies.sh
./scripts/install-dependencies.sh
```

Skrip menggunakan `sudo -A` bila sesi tidak berjalan sebagai root. File
`requirements.txt` berisi paket apt inti, PostgreSQL, Nginx, auditd, Fail2ban,
logrotate, Redis, dan cross compiler ARM64.

Paket `npm` tidak dipasang melalui apt. Node.js 24 dari NodeSource sudah
menyertakan npm, sehingga tidak terjadi konflik antara paket `nodejs` dan
`npm` dari repository Ubuntu.

## Ringkasan dukungan mesin

| Komponen | Dukungan | Status pengujian |
|---|---|---|
| Linux x86_64 | Direkomendasikan | Diuji pada Ubuntu 24.04.5 LTS |
| Linux ARM64/aarch64 | Didukung | Binary release berhasil di-cross-build dan diperiksa sebagai ELF ARM64 |
| Linux ARMv7/32-bit | Tidak diuji | Belum dijamin |
| Windows/macOS | Tidak didukung untuk collector | Collector bergantung pada `systemd`, `journalctl`, dan `systemctl` |
| Dashboard Next.js | Node.js 20.9+ atau 24 | Diuji dengan Node.js 24.22.2 |
| Rust collector | Rust 1.75+ | Diuji dengan Rust 1.100.1 |

Collector membutuhkan Linux dengan `systemd`. Untuk VPS ARM64, gunakan binary
`aarch64-unknown-linux-gnu` yang dibuat dari target ARM64. Dashboard dapat
berjalan terpisah pada Node.js 20.9+ atau Node.js 24.

## Konfigurasi collector

Gunakan satu perintah untuk mengisi seluruh konfigurasi:

```bash
chmod +x scripts/configure-sentinel.sh
./scripts/configure-sentinel.sh
```

Script meminta bot token, Telegram chat/user ID, URL, dan password dashboard.
Nilai secret ditulis ke file lokal yang diabaikan Git:

- `config/telegram-bot.env`
- `config/telegram-host.env`
- `config/sentinel.env`
- `config/dashboard.env`
- `dashboard/.env.local`

File secret dibuat dengan permission `0600`. Untuk otomatisasi, jalankan:

```bash
./scripts/configure-sentinel.sh --non-interactive
```

dengan environment variables `TELEGRAM_BOT_TOKEN`, `TELEGRAM_HOST_ID`,
`TELEGRAM_ADMIN_IDS`, `DASHBOARD_ADMIN_PASSWORD`,
`DASHBOARD_VIEWER_PASSWORD`, dan optional `DASHBOARD_SESSION_SECRET`.

### Bot credential

```env
# config/telegram-bot.env
TELEGRAM_BOT_TOKEN=123456789:replace-with-your-bot-token
```

### Host dan admin Telegram

```env
# config/telegram-host.env
TELEGRAM_HOST_ID=123456789
TELEGRAM_ADMIN_IDS=123456789,987654321
```

`TELEGRAM_HOST_ID` adalah chat ID tujuan notifikasi. `TELEGRAM_ADMIN_IDS`
adalah Telegram user ID yang boleh menjalankan perintah. Username Telegram
tidak digunakan untuk otorisasi.

### Monitoring dan storage

```env
# config/sentinel.env
MONITOR_INTERVAL_SECONDS=60
CPU_ALERT_PERCENT=85
RAM_ALERT_PERCENT=90
DISK_ALERT_PERCENT=90
BRAND_NAME=SMCYBER AI
DASHBOARD_URL=https://dashboard.smcyber.my.id

EVENT_STORAGE=jsonl
EVENT_LOG_PATH=/var/log/sm-cyber-sentinel/events.jsonl
RETENTION_DAYS=7

# Gunakan ini untuk PostgreSQL:
# EVENT_STORAGE=postgres
# DATABASE_URL=postgres://sentinel:change-me@127.0.0.1:5432/sentinel

WEBSITE_URLS=https://smcyber.my.id
API_HEALTH_URL=https://smcyber.my.id/api/health
AI_HEALTH_URL=https://smcyber.my.id/api/ai/health
DATABASE_HOST=127.0.0.1
DATABASE_PORT=5432
NGINX_LOG_PATH=/var/log/nginx/access.json
TRUSTED_PROXY_CIDRS=173.245.48.0/20,103.21.244.0/22,103.22.200.0/22,103.31.4.0/22
```

Untuk dashboard lokal, `dashboard/.env.local` dibuat oleh script konfigurasi.

## Nginx JSON dan Cloudflare

Gunakan [config/nginx-sentinel.conf](config/nginx-sentinel.conf). Log harus
berisi `remote_addr`, `cf_connecting_ip`,
`request_method`, `request_uri`, `status`, `http_user_agent`,
`http_referer`, `request_time`, dan `time_iso8601`.

Header `CF-Connecting-IP` hanya dipercaya jika koneksi sumber berada dalam
`TRUSTED_PROXY_CIDRS`. Jangan mempercayai header tersebut dari IP sembarang.

## Build dan test collector

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Binary:

```text
target/release/sm-cyber-sentinel
```

## PostgreSQL event store

Gunakan database dan user khusus dengan hak minimal:

```bash
sudo -u postgres psql
CREATE USER sentinel WITH PASSWORD 'change-me';
CREATE DATABASE sentinel OWNER sentinel;
```

Set:

```env
EVENT_STORAGE=postgres
DATABASE_URL=postgres://sentinel:change-me@127.0.0.1:5432/sentinel
```

Collector akan menjalankan migration `migrations/001_events.sql` saat startup.

## Menjalankan collector dan dashboard bersama

Lokal:

```bash
cargo run --release
```

Pemasangan penuh melalui satu script:

```bash
chmod +x scripts/deploy-sentinel.sh
./scripts/deploy-sentinel.sh
```

Script membuat akun `sentinel`, memasang binary collector dan dashboard,
menyalin konfigurasi, lalu mengaktifkan kedua unit `systemd`.

Periksa:

```bash
sudo systemctl status sm-cyber-sentinel
sudo systemctl status sm-cyber-dashboard
sudo journalctl -u sm-cyber-sentinel -f
```

Memulai `sm-cyber-sentinel` juga memulai `sm-cyber-dashboard` melalui
`Wants=sm-cyber-dashboard.service`. Dashboard tetap berjalan ketika SSH
diputus dan direstart otomatis oleh `systemd`.

## Dashboard Next.js

Dashboard menggunakan PostgreSQL bila `DATABASE_URL` tersedia. Bila tidak,
dashboard membaca JSONL dari `EVENT_LOG_PATH`.

```bash
cd dashboard
nano .env.local
npm install
npm run dev
```

Production:

```bash
npm run build
npm run start
```

Dashboard memiliki login admin/viewer, role-based navigation, event feed,
API `/api/events`, dan menu:

1. Overview
2. Server Monitoring
3. Server Activity
4. Website Monitoring
5. Visitor Analytics
6. Security Center
7. IP Intelligence
8. API Monitoring
9. AI Monitoring
10. Chatbot Monitoring
11. Database Monitoring
12. CloudPanel Monitoring
13. Event Explorer
14. Incident Management
15. Telegram Management
16. Audit Trail
17. Backup Center
18. User Management
19. Settings

## Menu Telegram dan dashboard

Kirim `/menu`, `/start`, atau `/help` untuk membuka control center Telegram.
Menu inline tersedia untuk:

- Open Dashboard
- AI Health
- API Health
- Server Status
- Full Report
- Recent Events
- Security
- Website
- Database

Kirim `/dashboard` untuk membuka menu dashboard khusus. `DASHBOARD_URL`
harus menggunakan HTTPS agar tombol Telegram Web App dapat dibuka. Untuk
domain dashboard, set domain bot melalui BotFather dengan `/setdomain`.

## Backup, upgrade, dan uninstall

Backup:

```bash
sudo cp -a /opt/sm-cyber-sentinel/config /opt/sm-cyber-sentinel-backup/
sudo pg_dump sentinel > sentinel-events.sql
```

Upgrade:

```bash
cargo build --release
sudo install -m 0755 target/release/sm-cyber-sentinel /usr/local/bin/
sudo systemctl restart sm-cyber-sentinel
```

Uninstall:

```bash
sudo systemctl disable --now sm-cyber-sentinel
sudo rm /etc/systemd/system/sm-cyber-sentinel.service
sudo systemctl daemon-reload
sudo rm /usr/local/bin/sm-cyber-sentinel
```

Jangan menghapus backup atau data event sebelum diverifikasi.

## Keamanan

- Bot token disimpan terpisah dan tidak ditampilkan pada output debug.
- Telegram command hanya diterima dari chat host dan allowlist user ID.
- Dashboard menggunakan signed session cookie dan role admin/viewer.
- Secret disimpan melalui environment file dengan permission `0640`.
- Collector dijalankan sebagai akun `sentinel`, bukan root.
- `systemd` mengaktifkan `NoNewPrivileges`, `PrivateTmp`, `ProtectSystem`,
  dan `ProtectHome`.
- Perintah yang mengubah sistem belum disediakan.
- Nginx hanya mempercayai Cloudflare header dari trusted CIDR.
- PostgreSQL menggunakan user aplikasi terpisah dan migration otomatis.

## Batasan

Parser SSH dan audit saat ini membaca journal. Untuk audit sistem penuh,
pasang `auditd` dan gunakan aturan audit yang sesuai. Dashboard menyediakan
shell modul; data khusus AI/API/incident memerlukan collector aplikasi
tambahan. Detail backlog tersedia di [BACKLOG.md](BACKLOG.md).
