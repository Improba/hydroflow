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
# The calculations of the engine and the restarts take most of the time. Every local check runs
# them all. GitHub runs this fixed set of them, those whose name holds one of these words. A new
# group of calculations stays local. The tests of all other programs run everywhere.
calculations=(base divided openings rivers restart)
short=(
    d1::d1b_bump_10 d1::d1c d2:: d3::d3_interface d8::d8_aligned
    current::g4 flood:: prototype:: sides:: basins:: closed:: passages:: weirs::
    exchange:: hard:: ramps:: boundaries:: preview:: visibility::
    staggered_runs_with_a_river resume_rejects cancelling deadline
)
if [[ $mode != rust-unit ]]; then
    if [[ ${GITHUB_ACTIONS:-} == true && $mode != --no-run ]]; then
        echo "GitHub runs a short set of calculations. Run scripts/ci.sh rust locally for all."
        others=()
        for file in crates/*/tests/*.rs xtask/tests/*.rs; do
            name=$(basename "$file" .rs)
            [[ " ${calculations[*]} " == *" $name "* ]] || others+=("$name")
        done
        cargo test "${args[@]}" "${others[@]/#/--test=}"
        cargo test "${args[@]}" "${calculations[@]/#/--test=}" -- "${short[@]}"
    else
        cargo test "${args[@]}" --test '*' "${warm[@]}"
    fi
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
