#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export PYTHONDONTWRITEBYTECODE=1

# Total budgets leave headroom for job startup.
# Scale budgets on busy local machines with CI_BUDGET_FACTOR (2 to 9).
# GitHub always enforces the reference budgets.
factor=${CI_BUDGET_FACTOR-1}
if [[ ! $factor =~ ^[1-9]$ || ( ${GITHUB_ACTIONS:-} == true && $factor != 1 ) ]]; then
    echo "CI_BUDGET_FACTOR must be an integer from 1 to 9, and 1 on GitHub" >&2
    exit 2
fi
results=()
status=0
run_step() {
    # Keep digits only because the decimal separator depends on the locale.
    local name=$1 budget=$(( $2 * factor )) start=${EPOCHREALTIME//[!0123456789]/} code=0
    shift 2
    printf '\n> %s\n' "$name"
    timeout --kill-after=1s "${budget}s" "$@" || code=$?
    # Record failures before calculating elapsed time.
    local verdict=OK
    if (( code != 0 )); then
        verdict="failed ($code)"
        if (( code == 124 || code == 137 )); then verdict="timed out"; fi
        status=1
    fi
    local now=${EPOCHREALTIME//[!0123456789]/}
    local elapsed=$(( (10#$now - 10#$start) / 1000 ))
    results+=("$(printf '%-16s %7d ms %6d s   %s' "$name" "$elapsed" "$budget" "$verdict")")
}

run_step Format 5 python3 scripts/check_files.py format
run_step Length 5 scripts/check_lines.sh
run_step Documentation 10 python3 scripts/check_docs.py
run_step Secrets 5 python3 scripts/check_files.py secrets
run_step Controls 25 python3 -m unittest discover -s scripts/tests -v
# Check the corpus locally until D0 introduces a dedicated Rust job on GitHub.
if [[ ${GITHUB_ACTIONS:-} != true ]]; then
    run_step Corpus 60 scripts/check_cases.sh
fi

printf '\n%-16s %10s %8s   %s\n' Step Duration Budget Result
printf '%s\n' "${results[@]}"
exit "$status"
