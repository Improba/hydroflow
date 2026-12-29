# L07 invariant threshold candidates

Codex (GPT-6.2 Sol) verified the registered draws, synthetic transfers and
roundoff envelope on 29 December 2026 using the C and Python replay below.

The [L07 draft](../../../../cases/l07-robustesse/case.toml) defines a
first-order binary64 run on 200 wall-bounded 48 by 48 beds, with 2,000
updates per draw. The [input replay](../reproducibility/README.md#l07-deterministic-random-beds)
fixes the integer generator, seed, draw order and initial volume. The
candidates use the exact-invariant `floating-point` basis and the registered
non-negotiable class and standard profile. They require written independent
review under [protocol sections 5, 6, 9 and 10](../../../../../docs/science/protocol.md#5-setting-thresholds)
before the collective R-B2 freeze.

| Metric | Proposed maximum | Basis for the maximum |
|---|---:|---|
| `min-depth` | `0 m` | The applied outward-flux budget and CFL 0.9 preserve depth in the first-order update. Negative stored depth fails the step. |
| `non-finite-count` | `0` | Every stored depth and both discharges must be finite at initialization and after each accepted update. |
| `volume-drift` | `1e-11` | The exact flux balance has zero drift. The binary64 budget covers 2,000 updates and a fixed row-major sum over 2,304 cells. |

## Physical invariants and the binary64 budget

The [2D model](../../../../../docs/science/models/shallow-water-2d.md#56-time-step)
bounds exact first-order outward transfer by 0.9 of the local depth, so
a wet cell retains at least 0.1 of its prior depth before accounting for
inflow. A strictly dry cell has zero outflow. Accepted values must be
finite and every negative depth, including one below the dry cutoff,
must be reported before any cleanup. The Manning update and dry cutoff
can change momentum while preserving depth. Signed zero is finite and
has zero negative part. NaN and either sign of infinity fail the
finiteness check. Finiteness is an explicit numerical validity condition
on the stored state, since depth positivity alone cannot establish it.

Wall mass flux is zero. Each interior face supplies the same mass flux
with opposite signs to its two cells. Bed corrections and Manning
friction act on momentum. Summing the exact depth update therefore
cancels the fluxes, and the common area of `1/16 m²` converts the depth
sum to volume. Each draw uses its own initial volume. Two deterministic
wet anchors guarantee an initial volume of at least `513/16384 m³`.
The initial sum is exact in binary64 because the depths are integer
multiples of `2^-10 m` and their integer sum is at most `2304 × 512`.
The area is an exact power of two.

The roundoff estimate assumes round-to-nearest binary64 and ordinary finite
arithmetic in the mass update, with normal or exactly zero intermediate
results. It requires the same mass flux for both sides, exactly zero
wall mass flux, and a total applied outward transfer at most the initial
depth in each accepted cell update. To see the bound, let `H` be the
pre-update sum of the nonnegative depths and `O` the domain sum of the
outward transfers expressed in depth units. Their incoming sum is also
`O`. The bound on outward transfer gives `H + 2O <= 3H`, the maximum sum
of absolute contributions to the cell updates before rounding.

The [documented update](../../../../../docs/science/models/shallow-water-2d.md#54-bed-slope-force-and-update)
groups the differences of opposing face fluxes by axis. A mass
contribution traverses at most four rounding operations from the stored
flux and time step to the updated depth (face difference, scaling,
and two subtractions). The common scaling by `1/dx = 1/dy = 4` is exact
in the assumed range. The same bound covers adding four already shared
depth increments. With unit roundoff `u = 2^-53` and
`gamma(k) = ku / (1 - ku)`, the update changes the global depth sum by
at most `3 gamma(4) H`. Iterate the upper and lower factors
`1 ± 3 gamma(4)` for up to 2,000 updates. Row-major binary64 summation
of the nonnegative depths adds a factor `1 ± gamma(2303)` at the
observed step. The initial sum is exact. The two volumes lie within a
factor of two, so their difference is exact by Sterbenz's lemma. The
last division contributes at most one unit roundoff. The resulting
relative budget is `2.921e-12` when rounded up in the last displayed digit.
The replay evaluates the bound as a rational number and rounds each reported
binary64 upper bound toward positive infinity.

The [historical roundoff rule](../seuils/CHALLENGE-SEUILS-2.md#tableau-final-des-seuils)
sets a separate allowance of `10 × 2,000 × 2.2e-16 × 1 = 4.4e-12`
and rounds it up to the next power of ten. Its `1e-11` maximum
covers the calculation bound without using measured drift to fit a
threshold. At integration, check the implemented arithmetic against
these assumptions, including the operator grouping, handling of
subnormal intermediates and applied flux budget. Keep the candidate
fixed when diagnosing a crossing.

## Machine replay and negative controls

The [runner](verify.py) reconstructs all deterministic initial states and
checks the 200 draw payload digests and the aggregate corpus digest against
the archived [input evidence](../reproducibility/results.json). The local
[C replay](replay.c) uses shared transfers across two internal faces,
with one wet/dry pair and opposing transfers on consecutive steps. It
feeds the same reducer the initialization and each of the 2,000
successive update frames. This is a synthetic mass-transfer witness and
metric replay on 400,200 frames. D1 still requires the actual
hydrostatic reconstruction, wall traces, Manning update, momentum
evolution and completed engine trajectories.

The [generated output](results.json) records the worst nominal reduction
and the following controls on draw 199. The draw's own initial volume is
the normalizer. Except where stated, faults appear only at step 1,000
and disappear before the final observation.

| Control | Expected observable |
|---|---|
| The thin donor overspends by `2^-32 m` but the neighbor receives the same amount | Negative depth crosses zero while volume passes. |
| A NaN in `qx`, an infinity in `qy` at the final step, and both faults in one run | Count one, one and two nonfinite values, with the volume verdict unavailable. |
| A one-sided transfer of `2^-26 m` from a wall-adjacent cell | Volume exceeds the cap while all depths remain nonnegative and all values remain finite. |
| The same leak at 90% and 110% of the absolute volume allowance for the draw | The lower perturbation passes and the upper one exceeds the cap. |
| Missing final step, repeated middle step, or a middle frame one cell short | The trajectory is invalid and has no volume verdict. |

D1 needs the raw `h, qx, qy` arrays for every physical cell at step zero
and every completed update, including the final one. Reject a missing
draw, a partial run, or an out-of-sequence, extra or malformed frame.
Check finiteness before assigning any volume verdict. Count finite
negative depths separately. Report seed, draw index, input digest,
step and cell when available, and retain the failing update
diagnostic if the engine stopped before producing a complete frame.

## Reproduction

Run from the repository root with Python 3.11 or later and a local C11
compiler named `cc`. The runner builds in a temporary directory, passes
the registered initial states to the replay and emits JSON on stdout.
No network or engine is needed.

```sh
report=validation/reports/gates/r0/random-invariants
python3 -B "$report/verify.py" | diff -u "$report/results.json" -
```
