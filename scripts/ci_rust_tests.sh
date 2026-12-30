#!/usr/bin/env bash
# Keep integration executables optimized. Unit harnesses do not run the timed validation profile.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
args=(--workspace --frozen --profile ci)
mode=${1:-all}
warm=()
case $mode in
    --no-run) warm=(--no-run) ;;
    all | rust | rust-unit) ;;
    *) exit 2 ;;
esac
if [[ $mode != rust-unit ]]; then
    cargo test "${args[@]}" --test '*' "${warm[@]}"
fi
if [[ $mode != rust ]]; then
    cargo test "${args[@]}" --lib --bins "${warm[@]}" \
        --config 'profile.ci.package.xtask.opt-level=0' \
        --config 'profile.ci.package.hydroflow-app.opt-level=0'
    cargo build "${args[@]}" --examples
    if [[ $mode != --no-run ]]; then
        cargo test "${args[@]}" --doc
    fi
fi
