# Dry strip, every fixed step

Codex (GPT-6) ran the pinned TELEMAC image offline on 29 December 2026.
The [original projection](../equal-grid/README.md) checks finite fields,
increasing times and the depths at nodes and over square footprints.
The second run covers every fixed step on both orientations of A06.
The minimum initial or updated depth was zero for both reductions. The
calculation remains on triangles. This result cannot establish equivalence
to a Cartesian update or positivity of a future engine.

## Why repeat the experiment?

With a nominal step of 1/128 s, the [variable run](variable.json) saved
767 of 768 updates on the six-second strip. Its first positive output
time was 2/128 s. The [fixed run](fixed.json) saved all 768 updates.
TELEMAC warns against fixed steps because of possible CFL violations.
All 768 recommended steps at the requested Courant number of 0.9 were
1/128 s on each orientation. The fixed run passed the historical final
depth and discharge candidates. Their acceptance remains separate.

The [independent record check](verify.py) verifies the archived input and
output hashes, reads the times from the double-precision records and checks
the entire initial record and all 767 common positive-time records byte for
byte. A one-byte depth change fails. Equality at common times cannot prove
anything about the missing variable-run state. The all-step result applies
only to the fixed run. A05 is included only in the variable run.

## Reproduction

From the repository root with the local qualified image, Python 3.11+ and Docker,
use the existing projection unchanged except for two steering entries in a
temporary copy. Only simulation inputs and outputs enter this comparison.

```sh
p=validation/reports/gates/r0
mkdir -p .work
out=$(mktemp -d "$PWD/.work/coverage-XXXXXX")
mkdir "$out/variable" "$out/fixed"
sed -e 's/LISTING PRINTOUT PERIOD = 100/LISTING PRINTOUT PERIOD = 1/' \
    -e 's/VARIABLE TIME-STEP = YES/VARIABLE TIME-STEP = NO/' \
    "$p/equal-grid/replay.py" > "$out/variant.py"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none \
    --label project=hydroflow --label lot=R-B3 --user "$(id -u):$(id -g)" \
    --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
    -v "$PWD/validation:/hydroflow/validation:ro" -v "$out:/results" "$image" \
    sh -ec '
        base=/hydroflow/validation/reports/gates/r0/equal-grid/replay.py
        nice -n 15 python3 -B "$base" /hydroflow /results/variable "$1" a06 a05 --nominal-time-step 0.0078125
        nice -n 15 python3 -B /results/variant.py /hydroflow /results/fixed "$1" a06 --nominal-time-step 0.0078125
    ' sh "$image"
for name in variable fixed; do
    diff -u "$p/step-coverage/$name.json" "$out/$name/results.json"
done
python3 -B "$p/step-coverage/verify.py" "$out/variable" "$out/fixed"
```
