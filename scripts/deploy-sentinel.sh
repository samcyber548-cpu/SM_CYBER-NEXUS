#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ "$(id -u)" -eq 0 ]]; then
    SUDO=()
else
    command -v sudo >/dev/null 2>&1 || {
        echo "sudo is required." >&2
        exit 1
    }
    SUDO=(sudo -A)
fi

if ! getent passwd sentinel >/dev/null; then
    "${SUDO[@]}" useradd --system --home /opt/sm-cyber-sentinel \
        --shell /usr/sbin/nologin sentinel
fi

"${SUDO[@]}" install -d -o sentinel -g sentinel -m 0750 \
    /opt/sm-cyber-sentinel \
    /opt/sm-cyber-sentinel/config \
    /opt/sm-cyber-sentinel/dashboard \
    /var/log/sm-cyber-sentinel

"${SUDO[@]}" install -m 0755 \
    "${ROOT_DIR}/target/release/sm-cyber-sentinel" \
    /usr/local/bin/sm-cyber-sentinel

"${SUDO[@]}" cp -a "${ROOT_DIR}/dashboard/." \
    /opt/sm-cyber-sentinel/dashboard/
"${SUDO[@]}" chown -R sentinel:sentinel /opt/sm-cyber-sentinel/dashboard

for file in telegram-bot.env telegram-host.env sentinel.env dashboard.env; do
    if [[ ! -f "/opt/sm-cyber-sentinel/config/${file}" ]]; then
        case "${file}" in
            telegram-bot.env)
                source="${ROOT_DIR}/config/telegram-bot.env"
                ;;
            telegram-host.env)
                source="${ROOT_DIR}/config/telegram-host.env"
                ;;
            sentinel.env)
                source="${ROOT_DIR}/config/sentinel.env"
                ;;
            dashboard.env)
                source="${ROOT_DIR}/config/dashboard.env"
                ;;
        esac
        "${SUDO[@]}" install -m 0640 -o sentinel -g sentinel \
            "${source}" "/opt/sm-cyber-sentinel/config/${file}"
    fi
done

"${SUDO[@]}" install -m 0644 \
    "${ROOT_DIR}/systemd/sm-cyber-sentinel.service" \
    /etc/systemd/system/sm-cyber-sentinel.service
"${SUDO[@]}" install -m 0644 \
    "${ROOT_DIR}/systemd/sm-cyber-dashboard.service" \
    /etc/systemd/system/sm-cyber-dashboard.service

"${SUDO[@]}" systemctl daemon-reload
"${SUDO[@]}" systemctl enable --now sm-cyber-dashboard.service
"${SUDO[@]}" systemctl enable --now sm-cyber-sentinel.service

echo "SENTINEL collector and dashboard services are installed."
echo "Review /opt/sm-cyber-sentinel/config/*.env before production use."
