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
# On GitHub, a failed test shows its name and message without opening the log.
if [[ ${GITHUB_ACTIONS:-} == true ]]; then
    exec > >(awk '/ panicked at /{print "::error::" $0; n = 4; next}
        n > 0 && NF {print "::error::" $0; n--; next}
        {print}
        END {fflush()}') 2>&1
fi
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
