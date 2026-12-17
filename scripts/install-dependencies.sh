#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REQUIREMENTS_FILE="${ROOT_DIR}/requirements.txt"

if [[ ! -f "${REQUIREMENTS_FILE}" ]]; then
    echo "Missing requirements file: ${REQUIREMENTS_FILE}" >&2
    exit 1
fi

if [[ "$(id -u)" -eq 0 ]]; then
    SUDO=()
else
    if ! command -v sudo >/dev/null 2>&1; then
        echo "sudo is required when this script is not run as root." >&2
        exit 1
    fi
    SUDO=(sudo -A)
fi

mapfile -t PACKAGES < <(
    grep -vE '^[[:space:]]*(#|$)' "${REQUIREMENTS_FILE}" |
        sed 's/[[:space:]]*#.*$//' |
        sed '/^[[:space:]]*$/d'
)

echo "Installing system packages..."
"${SUDO[@]}" apt-get update
"${SUDO[@]}" apt-get install -y "${PACKAGES[@]}"

if [[ ! -x "${HOME}/.cargo/bin/cargo" ]]; then
    echo "Installing Rust toolchain..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
        sh -s -- -y --profile default
fi

source "${HOME}/.cargo/env"
rustup target add aarch64-unknown-linux-gnu

if ! command -v node >/dev/null 2>&1 ||
    [[ "$(node -p 'process.versions.node.split(".")[0]')" -lt 20 ]]; then
    echo "Installing Node.js 24..."
    curl -fsSL https://deb.nodesource.com/setup_24.x -o /tmp/sentinel-nodesource.sh
    "${SUDO[@]}" bash /tmp/sentinel-nodesource.sh
    rm -f /tmp/sentinel-nodesource.sh
    "${SUDO[@]}" apt-get install -y nodejs
fi

if ! command -v npm >/dev/null 2>&1; then
    echo "npm is missing from the Node.js installation." >&2
    exit 1
fi

echo "Building Rust collector..."
cd "${ROOT_DIR}"
cargo build --release

echo "Installing and building dashboard..."
npm --prefix dashboard install
npm --prefix dashboard run build

echo "All SENTINEL dependencies and build targets are ready."
