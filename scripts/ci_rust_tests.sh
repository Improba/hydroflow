#!/usr/bin/env bash
# Keep integration executables optimized. Unit harnesses do not run the timed validation profile.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
args=(--workspace --frozen --profile ci)
warm=()
case ${1:-} in
    --no-run) warm=(--no-run) ;;
    "") ;;
    *) exit 2 ;;
esac
cargo test "${args[@]}" --test '*' "${warm[@]}"
cargo test "${args[@]}" --lib --bins "${warm[@]}" \
    --config 'profile.ci.package.xtask.opt-level=0' \
    --config 'profile.ci.package.hydroflow-app.opt-level=0'
cargo build "${args[@]}" --examples
if [[ -z ${1:-} ]]; then
    cargo test "${args[@]}" --doc
fi
