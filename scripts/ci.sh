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
        # The name of a failed step shows on GitHub without opening the log.
        if [[ ${GITHUB_ACTIONS:-} == true ]]; then printf '::error::%s %s\n' "$name" "$verdict"; fi
    fi
    local now=${EPOCHREALTIME//[!0123456789]/}
    local elapsed=$(( (10#$now - 10#$start) / 1000 ))
    results+=("$(printf '%-16s %7d ms %6d s   %s' "$name" "$elapsed" "$budget" "$verdict")")
}

job=${1:-all}
if [[ $# -gt 1 || ! "$job" =~ ^(hygiene|rust|rust-unit|front|all)$ ]]; then
    echo "Usage: scripts/ci.sh [hygiene|rust|rust-unit|front|all]" >&2
    exit 2
fi
if ! command -v cargo >/dev/null 2>&1 && [[ -x "${HOME:-}/.cargo/bin/cargo" ]]; then
    PATH="$HOME/.cargo/bin:$PATH"
fi
export CARGO_NET_OFFLINE=true CARGO_PROFILE=ci CARGO_INCREMENTAL=0
if [[ $job == hygiene || $job == all ]]; then
    run_step Format 5 python3 scripts/check_files.py format
    run_step Length 5 scripts/check_lines.sh
    run_step Documentation 10 python3 scripts/check_docs.py
    run_step Secrets 5 python3 scripts/check_files.py secrets
    run_step NpmPolicy 5 python3 scripts/check_npm.py
    run_step Accelerator 5 python3 scripts/check_accelerator.py
    run_step Controls 25 python3 -m unittest discover -s scripts/tests -v
    # The policy command needs no hydraulic optimization in this independent job.
    policy=(--frozen --profile ci -p xtask --config 'profile.ci.package.xtask.opt-level=0')
    run_step Policy 35 cargo run --quiet "${policy[@]}" -- policy
    run_step Rejections 10 cargo test "${policy[@]}" --test policy
fi
if [[ $job == rust* || $job == all ]]; then
    # Compile the same verifier for tests, corpus checks and timed smoke.
    # validate.sh still rechecks the digest against the binary and the live sources.
    HYDROFLOW_XTASK_BUILD_INPUTS_SHA256=$(scripts/validate.sh --build-inputs-sha256)
    export HYDROFLOW_XTASK_BUILD_INPUTS_SHA256
    budget=180
    if [[ ${CACHE_HIT:-false} != true ]]; then
        budget=280
    fi
    if [[ $job != rust ]]; then
        run_step Rustfmt 10 cargo fmt --all -- --check
        run_step Clippy "$budget" cargo clippy --workspace --profile ci --frozen --all-targets \
            -- -D warnings -A clippy::disallowed_methods
    fi
    run_step Tests "$budget" scripts/ci_rust_tests.sh "$job"
    if [[ $job != rust-unit ]]; then
        run_step Corpus 30 scripts/check_cases.sh
        run_step Smoke 30 python3 -B scripts/check_smoke.py
        if [[ ${GITHUB_ACTIONS:-} == true ]]; then
            echo "Staggered does not run on GitHub. Run scripts/ci.sh rust locally before merging."
        else
            run_step Staggered 120 python3 -B scripts/check_scheme.py staggered
        fi
    fi
fi

if [[ $job == front || $job == all ]]; then
    # CI starts without an npm cache. Only install dependencies from the lock.
    earlier_status=$status
    status=0
    run_step Install 55 npm --prefix front ci --ignore-scripts --no-audit --no-fund
    if (( status == 0 )); then
        run_step Bindings 10 npm --prefix front run check:types
        run_step Typecheck 25 npm --prefix front run typecheck
        run_step Lint 15 npm --prefix front run lint
        run_step Unit 10 npm --prefix front test
    fi
    status=$((status | earlier_status))
fi

printf '\n%-16s %10s %8s   %s\n' Step Duration Budget Result
printf '%s\n' "${results[@]}"
exit "$status"
