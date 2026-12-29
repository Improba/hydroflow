# Steady strip comparison

Before running the revised A08 or TELEMAC transfers, keep the historical oracle
limits as ceilings. Use 1.5 times the larger of the two measured errors rounded
up to two significant digits, capped by the historical candidate. Keep one cell
for jump position. Report external exceedances individually. A failing
degraded oracle run is required for every limit. Preserve the A08 failure
under the original startup and use the analytic steady branch for a maintenance
test to keep the inlet in the supported regime. The old case is at ea443cdd.

## Results

Codex (GPT-6, 29 December 2026) ran the in-house strip oracle and the
[qualified TELEMAC image](../code-tiers/telemac/README.md), checked the
analytic cells against the locked CSVs and challenged all nine limits. This
is pre-engine evidence for review. The case records and linked results use
the same physical comparison cells. The solvers advance different numerical
control volumes.

| Measured series | Detector / comparison (s) | Comparison with the historical ceilings |
| --- | ---: | --- |
| [Subcritical](subcritical.json) | 330 / 400 | TELEMAC exceeds the discharge limit |
| [Transcritical](transcritical.json) | 100 / 100 | TELEMAC exceeds the depth, discharge and outlet Froude limits |
| [Bump with jump](shock.json) | 610 / 700 | Both solvers stay inside both limits |
| [MacDonald](jump_100.json) | 540 / 600 | Both solvers stay inside both limits with revised startup |

Each JSON includes row errors in the units of the case metrics, maxima in
`comparison`, the reported external boundary fluxes in solver order (positive
inward), input hashes, result digests and the pinned image ID. The historical
rule at `4342740` preserves the [original proposals](../seuils/resultats/oracle-seuils-2.json)
as ceilings. The 50% margin follows the
[original challenge](../seuils/CHALLENGE-SEUILS-2.md) for first-order variation
between calculations. For position, retain one cell because the metric picks
a face, requiring the oracle error to stay within two thirds of a cell first.
This is a fixed resolution goal. External discrepancies remain visible even
when they exceed the ceiling. For example, taking the uncapped larger-error
rule on the transcritical case would admit the pressure defect on two
metrics. These limits test the specified first-order strip calculation and
are unsuitable as an envelope covering both methods. Keep the error levels
pre-registered given this sensitivity to implementation and projection.

## Setup and controls

The SWASHES references provide the steady flow parameters, bed, branch,
critical condition and jump locations. The strip width, mesh, initialization
and detection rule are project choices. [Subcritical](../../../../cases/a07-bosse-fluviale/case.toml)
and [shock](../../../../cases/a07-bosse-ressaut/case.toml) start at rest at
the outlet level. The [transcritical](../../../../cases/a07-bosse-transcritique/case.toml)
case starts dry below the crest to select the free supercritical exit.
The analytic programs regenerate every depth and discharge average. The
checks also derive the signed outlet Froude target from those averages and
both jump targets from the analytic modules.

The original [MacDonald](../../../../cases/a08-canal-frottement-ressaut/case.toml)
startup at rest at the downstream stage fails the
[boundary regime test](../../../../../docs/science/models/shallow-water-2d.md).
The prescribed discharge produces a supercritical inlet trace while its cell
is still subcritical. See `oracle.old` for the first refused step on both
axes, `telemac_old` for the separate 800 s trial and the historical proposal
for the unchecked run and controls. The original TELEMAC transfer also
misses the prescribed flux substantially. Neither value supplies a valid
steady error for the specified boundary law. Initializing from the same
analytic branch, including its nonzero flow, leaves physical forcing, bed and
friction unchanged and avoids an incompatible startup. The revised external
run still has a small discharge discrepancy (4.001448 vs 4 m³/s). This case
tests preservation only. Returning the initial field unchanged would also
meet the final tolerances. Require actual integration records in D1 and use
the bump tests for startup.

[The replay](steady.py) repeats the end bed increments and adds the limited
open-face slope correction to the in-house research oracle. It checks every
prescribed interior and face normal regime before applying the step. At the
free exit it counts active subcritical or critical use and backflow separately.
The oracle is an independent prototype with its own HLLC arithmetic and dry
handling. This experiment supplies error levels and excludes incompatible
boundaries. It does not certify every safeguard in the D1 model sheet.

A separate x strip checks depth and longitudinal discharge on every row
at successive 10 s stops. Divide each change in L1 by the preceding L1,
using the analytic norm when the initial discharge vanishes. Round the
first simultaneous crossing of the case criterion upward to a multiple of
100 s. Restart from time zero for all measurements, using a single final
stop on each axis. A pressure term 5% too high in the numerical flux
violates eight limits. Imposing 10% excess outlet stage on the bump with a
jump violates the remaining position limit. Neither fault supplies a steady
solution. [The comparison](compare.py) recomputes the capped values and
rejects a limit that admits all its degraded runs.

## External transfer and replay

[The transfer](transfer.py) samples the analytic bed on the vertices of each
split square and uses nodal depth and velocity. The transcritical crest node
takes half of the upstream depth at the discontinuity. A08 uses the analytic
point values for the revised startup. Boundary types are imposed discharge
(total flow equals width times unit discharge), prescribed elevation or free
exit, and lateral walls. Both orientations use first-order HLLC, double
precision and the case Courant target. TELEMAC has its own discrete forcing,
wetting and time step rules. Its prior qualification covers the published
controls only. This transfer tests the same comparison grid, norms, rows
and final times. The [projection](../equal-grid/replay.py) integrates affine
depth and the quadratic product of depth and longitudinal velocity in the two
triangles of each square. Checks cover regenerated input bytes, restart
values, mesh, bed, finiteness of stored frames and final time.

Use the local research archive matching the hashes and versions in the
results. Run from the repository root with assertions enabled. Keep the
external source and binary outputs outside Git.

```sh
set -eu
report=validation/reports/gates/r0/steady-strips
science=../conception/essais/science
py=$science/.venv/bin/python
export PYTHONPATH=validation/references:$science/oracle-seuils:$report/../equal-grid:$report
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
mkdir -p .work
out=$(mktemp -d "$PWD/.work/steady-XXXXXX")
"$py" -B "$report/steady.py" "$out"
"$py" -B "$report/transfer.py" "$out"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none --label project=hydroflow --label lot=R-B2 \
  --user "$(id -u):$(id -g)" --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
  -v "$out/transfer:/results" "$image" sh -ec '
    for d in /results/a*
    do
      (cd "$d" && nice -n 15 telemac2d.py strip.cas > solver.log 2>&1) &
    done
    wait'
"$py" -B "$report/compare.py" "$out"
```
