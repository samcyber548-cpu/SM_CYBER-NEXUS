#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
COLLECTOR_BINARY="${ROOT_DIR}/target/release/sm-cyber-sentinel"

if [[ "$(id -u)" -eq 0 ]]; then
    SUDO=()
else
    command -v sudo >/dev/null 2>&1 || {
        echo "sudo is required." >&2
        exit 1
    }
    SUDO=(sudo -A)
fi

if [[ ! -x "${COLLECTOR_BINARY}" ]]; then
    echo "Collector binary not found. Building release binary..."
    if [[ ! -x "${HOME}/.cargo/bin/cargo" ]]; then
        echo "Rust/Cargo is required. Run ./scripts/install-dependencies.sh first." >&2
        exit 1
    fi
    source "${HOME}/.cargo/env"
    cd "${ROOT_DIR}"
    cargo build --release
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
    "${COLLECTOR_BINARY}" \
    /usr/local/bin/sm-cyber-sentinel

"${SUDO[@]}" cp -a "${ROOT_DIR}/dashboard/." \
    /opt/sm-cyber-sentinel/dashboard/
"${SUDO[@]}" chown -R sentinel:sentinel /opt/sm-cyber-sentinel/dashboard

for file in telegram-bot.env telegram-host.env sentinel.env dashboard.env; do
    if [[ ! -f "/opt/sm-cyber-sentinel/config/${file}" ]]; then
        source="${ROOT_DIR}/config/${file}"
        if [[ ! -f "${source}" ]]; then
            echo "Missing ${source}. Run ./scripts/configure-sentinel.sh first." >&2
            exit 1
        fi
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
