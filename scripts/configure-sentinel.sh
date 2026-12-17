#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG_DIR="${ROOT_DIR}/config"
TEMPLATE_DIR="${CONFIG_DIR}/templates"
DASHBOARD_ENV="${ROOT_DIR}/dashboard/.env.local"

usage() {
    cat <<'EOF'
Usage: ./scripts/configure-sentinel.sh [--non-interactive]

Interactive mode asks for Telegram and dashboard settings.
Non-interactive mode reads the following environment variables:
  TELEGRAM_BOT_TOKEN, TELEGRAM_HOST_ID, TELEGRAM_ADMIN_IDS,
  DASHBOARD_URL, WEBSITE_URLS, API_HEALTH_URL, AI_HEALTH_URL,
  DASHBOARD_ADMIN_USER, DASHBOARD_ADMIN_PASSWORD,
  DASHBOARD_VIEWER_USER, DASHBOARD_VIEWER_PASSWORD,
  DASHBOARD_SESSION_SECRET
EOF
}

NON_INTERACTIVE=false
if [[ "${1:-}" == "--non-interactive" ]]; then
    NON_INTERACTIVE=true
elif [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
    usage
    exit 0
elif [[ $# -gt 0 ]]; then
    usage >&2
    exit 1
fi

prompt_value() {
    local label="$1"
    local default="${2:-}"
    local value=""
    if [[ -n "${default}" ]]; then
        read -r -p "${label} [${default}]: " value
        value="${value:-${default}}"
    else
        read -r -p "${label}: " value
    fi
    printf '%s' "${value}"
}

prompt_secret() {
    local label="$1"
    local value=""
    read -r -s -p "${label}: " value
    printf '\n' >&2
    printf '%s' "${value}"
}

require_value() {
    local name="$1"
    local value="$2"
    if [[ -z "${value}" || "${value}" == replace-* ]]; then
        echo "${name} is required." >&2
        exit 1
    fi
}

normalize_secret() {
    printf '%s' "$1" | tr -d '\r\n'
}

if [[ "${NON_INTERACTIVE}" == true ]]; then
    BOT_TOKEN="${TELEGRAM_BOT_TOKEN:-}"
    HOST_ID="${TELEGRAM_HOST_ID:-}"
    ADMIN_IDS="${TELEGRAM_ADMIN_IDS:-}"
    DASHBOARD_URL_VALUE="${DASHBOARD_URL:-}"
    WEBSITE_URLS="${WEBSITE_URLS:-https://smcyber.my.id}"
    API_HEALTH_URL="${API_HEALTH_URL:-https://smcyber.my.id/api/health}"
    AI_HEALTH_URL="${AI_HEALTH_URL:-}"
    ADMIN_USER="${DASHBOARD_ADMIN_USER:-admin}"
    ADMIN_PASSWORD="${DASHBOARD_ADMIN_PASSWORD:-}"
    VIEWER_USER="${DASHBOARD_VIEWER_USER:-viewer}"
    VIEWER_PASSWORD="${DASHBOARD_VIEWER_PASSWORD:-}"
    SESSION_SECRET="${DASHBOARD_SESSION_SECRET:-}"
else
    echo "SMCYBER AI configuration"
    BOT_TOKEN="$(prompt_secret "New Telegram bot token")"
    HOST_ID="$(prompt_value "Telegram host/chat ID")"
    ADMIN_IDS="$(prompt_value "Telegram admin user ID(s), comma-separated")"
    DASHBOARD_URL_VALUE="$(prompt_value "Dashboard HTTPS URL" "https://dashboard.smcyber.my.id")"
    WEBSITE_URLS="$(prompt_value "Website URL(s), comma-separated" "https://smcyber.my.id")"
    API_HEALTH_URL="$(prompt_value "API health URL" "https://smcyber.my.id/api/health")"
    AI_HEALTH_URL="$(prompt_value "AI health URL (leave blank until ready)" "")"
    ADMIN_USER="$(prompt_value "Dashboard admin username" "admin")"
    ADMIN_PASSWORD="$(prompt_secret "Dashboard admin password")"
    VIEWER_USER="$(prompt_value "Dashboard viewer username" "viewer")"
    VIEWER_PASSWORD="$(prompt_secret "Dashboard viewer password")"
    SESSION_SECRET="$(prompt_secret "Dashboard session secret (leave blank to generate)")"
fi

BOT_TOKEN="$(normalize_secret "${BOT_TOKEN}")"
SESSION_SECRET="$(normalize_secret "${SESSION_SECRET}")"

require_value "TELEGRAM_BOT_TOKEN" "${BOT_TOKEN}"
require_value "TELEGRAM_HOST_ID" "${HOST_ID}"
require_value "TELEGRAM_ADMIN_IDS" "${ADMIN_IDS}"
require_value "DASHBOARD_ADMIN_PASSWORD" "${ADMIN_PASSWORD}"
require_value "DASHBOARD_VIEWER_PASSWORD" "${VIEWER_PASSWORD}"

TOKEN_PART="${BOT_TOKEN#*:}"
if [[ ! "${BOT_TOKEN}" =~ ^[0-9]+:[A-Za-z0-9_-]+$ ]] ||
    [[ "${TOKEN_PART}" == "${BOT_TOKEN}" ]] ||
    [[ "${#TOKEN_PART}" -lt 20 ]]; then
    echo "TELEGRAM_BOT_TOKEN format is invalid." >&2
    exit 1
fi
if [[ ! "${HOST_ID}" =~ ^-?[0-9]+$ ]]; then
    echo "TELEGRAM_HOST_ID must be numeric." >&2
    exit 1
fi
if [[ ! "${ADMIN_IDS}" =~ ^[0-9]+(,[0-9]+)*$ ]]; then
    echo "TELEGRAM_ADMIN_IDS must contain numeric IDs separated by commas." >&2
    exit 1
fi

if [[ -z "${SESSION_SECRET}" ]]; then
    if command -v openssl >/dev/null 2>&1; then
        SESSION_SECRET="$(openssl rand -hex 32)"
    else
        echo "openssl is required to generate DASHBOARD_SESSION_SECRET." >&2
        exit 1
    fi
fi

mkdir -p "${CONFIG_DIR}"

cat > "${CONFIG_DIR}/telegram-bot.env" <<EOF
TELEGRAM_BOT_TOKEN=${BOT_TOKEN}
EOF

cat > "${CONFIG_DIR}/telegram-host.env" <<EOF
TELEGRAM_HOST_ID=${HOST_ID}
TELEGRAM_ADMIN_IDS=${ADMIN_IDS}
EOF

cat > "${CONFIG_DIR}/sentinel.env" <<EOF
MONITOR_INTERVAL_SECONDS=60
CPU_ALERT_PERCENT=85
RAM_ALERT_PERCENT=90
DISK_ALERT_PERCENT=90
BRAND_NAME=SMCYBER AI
DASHBOARD_URL=${DASHBOARD_URL_VALUE}
EVENT_STORAGE=jsonl
EVENT_LOG_PATH=/var/log/sm-cyber-sentinel/events.jsonl
RETENTION_DAYS=7
WEBSITE_URLS=${WEBSITE_URLS}
API_HEALTH_URL=${API_HEALTH_URL}
AI_HEALTH_URL=${AI_HEALTH_URL}
DATABASE_HOST=127.0.0.1
DATABASE_PORT=5432
TRUSTED_PROXY_CIDRS=173.245.48.0/20,103.21.244.0/22,103.22.200.0/22,103.31.4.0/22
NGINX_LOG_PATH=/var/log/nginx/access.json
EOF

cat > "${CONFIG_DIR}/dashboard.env" <<EOF
DASHBOARD_ADMIN_USER=${ADMIN_USER}
DASHBOARD_ADMIN_PASSWORD=${ADMIN_PASSWORD}
DASHBOARD_VIEWER_USER=${VIEWER_USER}
DASHBOARD_VIEWER_PASSWORD=${VIEWER_PASSWORD}
DASHBOARD_SESSION_SECRET=${SESSION_SECRET}
EVENT_LOG_PATH=/var/log/sm-cyber-sentinel/events.jsonl
EOF

cp "${CONFIG_DIR}/dashboard.env" "${DASHBOARD_ENV}"
chmod 0600 "${CONFIG_DIR}/telegram-bot.env" \
    "${CONFIG_DIR}/telegram-host.env" \
    "${CONFIG_DIR}/sentinel.env" \
    "${CONFIG_DIR}/dashboard.env" \
    "${DASHBOARD_ENV}"

echo "Configuration written to config/*.env and dashboard/.env.local."
echo "Secret files are mode 0600."
