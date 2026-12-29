# Exact controls for mixed error-level cases

Split eight existing exact metrics into five associated draft cases at the same
setups and profiles. Each associated case uses the `exact-invariant` family,
`non-negotiable` class and `exact` reference. This gives conservation and
positivity their own blocking disposition in A11 and L02, whose accuracy
cases are pre-registered. A05, A06 and A10 retain their mandatory accuracy class.
The [protocol](../../../../../docs/science/protocol.md#3-case-classes-and-failure-handling)
defines the disposition of both classes.

The [historical audit](../seuils/audit-seuils2.txt) rejected roundoff bounds on
mixed `error-level` cases because the family accepts only `oracle` or
`third-party` threshold bases. The [corpus review](../corpus-review/README.md#error-levels-and-measurements)
proposed pairing these cases with exact invariants at identical settings.
The [migration preview](check.py) uses the existing family rules and preserves
the coverage, metrics, reference and classification of each accuracy case.
The only parent text edits in the preview are the claims summarizing their
remaining accuracy metrics.

| Case | Exact metric coverage | Historical first-order maximum |
|---|---|---:|
| A05 | Final depth transposition on the two wall-strip orientations | `1e-14 m` |
| A06 | Final depth transposition on the two wall-strip orientations | `1e-14 m` |
| A06 | Negative part of depth over every cell, step and orientation | `0 m` |
| A10 | Longitudinal discharge sign reversals over every cell, step and orientation | `0` |
| A11 | Negative part of depth over every cell and step | `0 m` |
| A11 | Maximum relative drift from initial volume over every step of one period | `1e-12` |
| L02 | Maximum relative drift from each initial volume over each ten-period run, separately for the planar and radial basins | Pending for both |

The [roundoff rule](../seuils/CHALLENGE-SEUILS-2.md#tableau-final-des-seuils)
uses the next power of ten above `10 × N × 2.2e-16 × scale`. The two
transposition entries retain the historical 135 and 154 steps and depth scale
of 0.005 m. The A11 volume entry retains the historical 385 steps and unit
scale. The positivity and count bounds are exactly zero. The [2D model](../../../../../docs/science/models/shallow-water-2d.md)
gives the discrete properties for shared wall-bounded mass flux and
nonnegative depths. Transposition compares corresponding cells of the
two orientations at the final time. Sign preservation in A10 follows from
the initially uniform discharge and the positive divisor in the implicit
Manning update with copied outflow states. Review the handling of zero
between two nonzero samples when the case is ratified. The synthetic witness
uses the previous nonzero sign so a zero sample cannot hide a reversal.

## Evidence and limits

The [results](results.json) pin the archived audit, the targeted replay and
the five source definitions by SHA-256. Each pair also carries the hash of the
original raw setup body, including comments and whitespace. The preview
checks byte equality for this body across the original and both proposed
definitions. It checks matching profiles, model and capabilities, exact
metric coverage and unchanged accuracy criteria. The source definitions
and historical reports remain the evidence inputs.

The [targeted replay](../threshold-review/targeted-replay.json) provides an
archived nominal reduction and a deliberate fault that crosses each of the
six historical maxima. One-cell shifts discriminate transposition, a
reversed friction update discriminates the sign count, and injected negative
depth and water loss discriminate the corresponding reducers. Those archived
injections witness metric sensitivity in copied states. They leave the full
new case execution, including both orientations and every step where
specified, for later review. The [synthetic tests](test_preview.py) exercise
intermediate-step faults that disappear by the last snapshot, missing
observations, NaN and infinity versus genuine zero, a mass-balanced negative
depth, and a volume loss with all depths nonnegative. They also check that the
preview rejects missing controls, weaker caps, an altered setup and early
promotion. L02 has no applicable archived cap or ten-period trajectory
witness. Review a separately justified roundoff budget for each basin and
nominal and defective all-step replays at the pinned 200 by 200 setup.
Normalize each run by its own finite, positive initial volume.

## Reproduction and ratification

Codex (GPT-6) verified the preview using the historical reductions, synthetic
controls and the local Rust case tooling at revision `466acf9`. Reproduce
from this worktree with Python 3.11 or later and the cached Cargo
dependencies.

```sh
mixed_report=validation/reports/gates/r0/mixed-invariants
mixed_build=$(mktemp -d)
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$mixed_build" \
  cargo build --locked --manifest-path xtask/Cargo.toml
python3 -B "$mixed_report/test_preview.py"
python3 -B "$mixed_report/check.py" --xtask "$mixed_build/debug/xtask" | diff -u "$mixed_report/results.json" -
python3 -B "$mixed_report/check.py" --patch
```

The optional `--xtask` check writes the preview only into a disposable copy.
It checks all 33 drafts, regenerates and checks the matrix, verifies the
lockfile bytes and checks the paired smoke and standard selections. Two
separate corruptions exercise `xtask` rejection of a roundoff threshold on
accuracy and a pre-registered exact invariant. Its use of `--no-git` makes
this evidence a format and classification check.

Treat the split as one evidence change for written review. Before the
collective freeze, ratify the mapping and require both cases in each pair to
be selected at the declared profile and evaluated from the same verified
settings and inputs.
Refresh the A11 digest for L08 in the same change and repeat the
[byte comparison controls](../reproducibility/README.md). The preview alone
changes the A11 digest and cannot be applied verbatim.
Preserve common setup provenance when the exact case initializes from a
module or data referenced by the accuracy case. Carry
each exact verdict into the mandatory gate checks even when the paired
accuracy discrepancy qualifies for pre-registered treatment. Review the
paired selection and missing-case behavior when D1 wires the execution.
Sections [5 and 6](../../../../../docs/science/protocol.md#5-setting-thresholds)
still require the accuracy thresholds to qualify individually with matched
oracle and third-party evidence and deliberate degradation. Sections
[9 and 10](../../../../../docs/science/protocol.md#9-changing-the-definition-of-evidence)
govern the written independent ratification. The
[R-B2 plan](../../../../../docs/plans/archive/r0.md#r-b2-corpus-references-and-thresholds)
places promotion in a single freeze before the first engine result.
