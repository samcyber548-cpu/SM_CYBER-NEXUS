# SMCYBER AI - Requirements

## Sistem operasi

- Linux dengan `systemd`.
- Ubuntu 22.04/24.04 atau Debian 12 direkomendasikan.
- Arsitektur `x86_64` atau `aarch64`.
- Akses `sudo` untuk deployment.
- Sinkronisasi waktu NTP/chrony.

## Perangkat lunak collector

| Komponen | Wajib | Fungsi |
|---|---:|---|
| Rust 1.75+ | Saat build | Kompilasi collector |
| Cargo | Saat build | Dependency management |
| `systemd` | Ya | Menjalankan collector |
| `systemctl` | Ya | Status layanan |
| `journalctl` | Ya | SSH dan audit journal |
| `pg_isready` | Opsional | Health check PostgreSQL |
| `nginx` | Opsional | Website access log |
| `postgresql` | Opsional | Event store |
| `redis-server` | Opsional | Antrean lanjutan |
| `openssh-server` | Opsional | SSH monitoring |

## Dashboard

- Node.js 20.9+ atau Node.js 24.
- npm 10+.
- PostgreSQL atau JSONL event source.
- `DASHBOARD_SESSION_SECRET` dengan panjang acak yang kuat.

## Telegram

Sediakan:

```env
TELEGRAM_BOT_TOKEN=123456789:replace-with-your-bot-token
TELEGRAM_HOST_ID=123456789
TELEGRAM_ADMIN_IDS=123456789,987654321
```

- Bot harus dapat mengirim pesan ke `TELEGRAM_HOST_ID`.
- Semua `TELEGRAM_ADMIN_IDS` harus berupa Telegram user ID numerik.
- Username Telegram tidak digunakan untuk otorisasi.
- VPS harus memiliki akses HTTPS ke `api.telegram.org`.

## Collector configuration

Run the one-command configuration helper:

```bash
./scripts/configure-sentinel.sh
```

It writes local secret files with mode `0600`.

```env
MONITOR_INTERVAL_SECONDS=60
CPU_ALERT_PERCENT=85
RAM_ALERT_PERCENT=90
DISK_ALERT_PERCENT=90

EVENT_STORAGE=jsonl
EVENT_LOG_PATH=/var/log/sm-cyber-sentinel/events.jsonl
RETENTION_DAYS=7

# EVENT_STORAGE=postgres
# DATABASE_URL=postgres://sentinel:change-me@127.0.0.1:5432/sentinel

WEBSITE_URLS=https://smcyber.my.id
API_HEALTH_URL=https://smcyber.my.id/api/health
AI_HEALTH_URL=https://smcyber.my.id/api/ai/health
DATABASE_HOST=127.0.0.1
DATABASE_PORT=5432
NGINX_LOG_PATH=/var/log/nginx/access.json
TRUSTED_PROXY_CIDRS=173.245.48.0/20,103.21.244.0/22
```

Batas:

- `MONITOR_INTERVAL_SECONDS` harus lebih besar dari nol.
- Ambang CPU/RAM/disk harus antara 0 dan 100.
- `RETENTION_DAYS` harus lebih besar dari nol.
- `EVENT_STORAGE` hanya `jsonl` atau `postgres`.
- `DATABASE_URL` wajib jika backend `postgres`.
- `DATABASE_PORT` harus valid.
- `TRUSTED_PROXY_CIDRS` harus berupa CIDR valid.

## PostgreSQL

PostgreSQL event store membutuhkan database dan user khusus:

```sql
CREATE USER sentinel WITH PASSWORD 'change-me';
CREATE DATABASE sentinel OWNER sentinel;
```

Collector menjalankan migration `migrations/001_events.sql`.
Database harus memiliki hak `CREATE TABLE`, `CREATE INDEX`, dan
`INSERT/SELECT/DELETE` untuk tabel `sentinel_events`.

## Nginx JSON log

Gunakan `config/nginx-sentinel.conf`. Format log minimum:

```json
{
  "remote_addr": "$remote_addr",
  "cf_connecting_ip": "$http_cf_connecting_ip",
  "host": "$host",
  "request_method": "$request_method",
  "request_uri": "$request_uri",
  "status": "$status",
  "http_user_agent": "$http_user_agent",
  "http_referer": "$http_referer",
  "request_time": "$request_time",
  "time_iso8601": "$time_iso8601"
}
```

Hanya trust `CF-Connecting-IP` dari `TRUSTED_PROXY_CIDRS`.

## Hak akses

Gunakan akun sistem `sentinel`:

```bash
sudo useradd --system --home /opt/sm-cyber-sentinel --shell /usr/sbin/nologin sentinel
```

File environment harus `0640`, dimiliki `sentinel:sentinel`.
Collector tidak memerlukan root untuk monitoring baca.

## Build

```bash
sudo apt update
sudo apt install -y build-essential curl postgresql-client
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
cargo build --release
```

## Deployment collector

```bash
sudo mkdir -p /opt/sm-cyber-sentinel/config
sudo install -m 0755 target/release/sm-cyber-sentinel /usr/local/bin/sm-cyber-sentinel
sudo install -m 0640 config/telegram-bot.env /opt/sm-cyber-sentinel/config/
sudo install -m 0640 config/telegram-host.env /opt/sm-cyber-sentinel/config/
sudo install -m 0640 config/sentinel.env /opt/sm-cyber-sentinel/config/
sudo chown -R sentinel:sentinel /opt/sm-cyber-sentinel
sudo install -m 0644 systemd/sm-cyber-sentinel.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now sm-cyber-sentinel
```

Verifikasi:

```bash
sudo systemctl status sm-cyber-sentinel
sudo journalctl -u sm-cyber-sentinel -f
```

Verifikasi unit secara lokal:

```bash
systemd-analyze verify systemd/sm-cyber-sentinel.service
```

Jika executable belum dipasang ke `/usr/local/bin`, copy binary ke lokasi
tersebut sebelum menjalankan verifikasi.

## Dashboard

```bash
cd dashboard
edit dashboard/.env.local
npm install
npm run build
npm run start
```

`DASHBOARD_ADMIN_PASSWORD` dan `DASHBOARD_VIEWER_PASSWORD` harus unik.
`DASHBOARD_SESSION_SECRET` harus berupa secret acak dan tidak dibagikan.

## Backup

```bash
sudo cp -a /opt/sm-cyber-sentinel/config /opt/sm-cyber-sentinel-backup/
sudo pg_dump sentinel > sentinel-events.sql
```

## Upgrade

```bash
cargo build --release
sudo install -m 0755 target/release/sm-cyber-sentinel /usr/local/bin/
sudo systemctl restart sm-cyber-sentinel
```

## Uninstall

```bash
sudo systemctl disable --now sm-cyber-sentinel
sudo rm /etc/systemd/system/sm-cyber-sentinel.service
sudo systemctl daemon-reload
sudo rm /usr/local/bin/sm-cyber-sentinel
```
