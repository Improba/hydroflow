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
# Long calculations, over five seconds each on four threads. They run
# on every local check. GitHub skips them, and runs any test that is not named here.
long=(
    d1::d1a_plate_both_axes d1::d1b_bump_40_to_80 d3::d3_closed_0 d3::d3_closed_2 d3::d3_open
    d4::d4_threads d5::d5_ d7::d7_ d8::d8_oblique d8::d8_wave_oblique d9::d9_channel
    radial::d5_reference_converges
    against_base::g3_rows_and_columns against_base::g3_without_division
    current::g10b_a_noise_decays_at_froude_3 random::g2_random_grounds
    steady::o1_crest steady::o3_free_gate
    a_river_that_stops_drains a_steady_river_settles a_flood_enters_a_dry_valley
    rest::a_rippled_lake rest::disturbed_uniform_flow
    studio_checks_saves_and_launches_a_large_study
)
skip=()
if [[ $mode != rust-unit ]]; then
    if [[ ${GITHUB_ACTIONS:-} == true ]]; then
        skip=("${long[@]/#/--skip=}")
        echo "Skipped on GitHub, run scripts/ci.sh rust locally: ${long[*]}"
    fi
    cargo test "${args[@]}" --test '*' "${warm[@]}" -- "${skip[@]}"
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
