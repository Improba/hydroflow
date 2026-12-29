#!/usr/bin/env bash
# Contrôle du corpus de validation : format des cas, verrou, matrice à jour, tests de l'exécutable.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if ! command -v cargo >/dev/null 2>&1 && [[ -x "${HOME:-}/.cargo/bin/cargo" ]]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo introuvable : contrôle du corpus non exécuté" >&2
    exit 2
fi
export CARGO_NET_OFFLINE=${CARGO_NET_OFFLINE-true}
cargo_profile="${CARGO_PROFILE:-dev}"
xtask=(cargo run --quiet --locked --profile "$cargo_profile" -p xtask --)
"${xtask[@]}" check
"${xtask[@]}" matrix --check
if [[ ${1-} == --tests ]]; then
    cargo test --quiet --locked --profile "$cargo_profile" -p xtask
fi
