# Final-state regression references

The reference for each regression comes from the clean first-order
commit `1e54e90be6cd9dcf87db8dc8ec4bf1b88f5b4bc7`. The
[scientific standard report](../../reports/gates/d1/threads/standard.json)
records passing scientific thresholds for A04 and A06. Those cases and their
thresholds are the scientific evidence. The two regression cases measure
replay differences against the archived engine output.

| Regression | Source case | Final records |
|---|---|---|
| [R01](../../cases/r01-circular-dam-break/case.toml) | [A04](../../cases/a04-symetries/case.toml) | The 100 × 100 square after 100 accepted steps |
| [R02](../../cases/r02-dry-bed-dam-break/case.toml) | [A06](../../cases/a06-rupture-fond-sec/case.toml) | The 400 × 4 and 4 × 400 strips at 6 s |

Each provenance file records the source case file, report, engine and CLI
digests, toolchain, numerical configuration, run shapes, study digests, full
trace digests and final record digests. The regression case files retain the
input parameters as used for these runs and declare the provenance and record
digests. Each `.f64le` file is the last record copied directly from the
verified accepted-step trace. It contains an unsigned 64-bit step index, a
binary64 time in seconds, then the full binary64 fields `h`, `qx`, `qy`,
in that order. All values are little-endian. Each field is flattened in
row-major order from the southwest, with x varying fastest. Depth is in m
and unit-width discharges are in m²/s.

## Thresholds and review

The runner takes the greatest absolute difference in each field across every
cell and run. The independently reviewed standard-profile thresholds are mandatory. Each threshold uses a replay allowance of `1e-12` times the
characteristic scale fixed by the inputs. The depth scale is the initial
maximum depth `H`. The unit-width discharge scale is `H sqrt(g H)` in both
directions, including the transverse direction in the strip. The discharge
limits round up to one or two significant digits. This allowance targets
small floating-point differences around replay on the same first-order
configuration. Its scale comes from the input, independent of the observed
error. There is no claim of a platform-independent roundoff bound.

An agent reconstructed the serialized studies from the scientific case
files, matched the studies to the passing report, and reproduced each trace
with the report's exact CLI. The comparison retains both orientations
individually in the run list and includes every cell of both in the maxima.
The fixtures include tests for changed input, run identity, digest, shape and
field values. Under [V4](../../../docs/plans/conventions.md#54-roles-and-models),
an independent GPT-6 Astra reviewer verified the three traces and both
provenance files at `c8792a1` and approved the format, references,
parameters, thresholds and mandatory status on 30 December 2026.
The case records and lock preserve this decision.

## Reproducing the archives

Use Python 3.11 or later from the repository root with the archived release
executable. Create `.work/` if necessary.

```sh
python3 validation/references/regression/reproduce.py --cli .work/reference-cli
```

The program checks the original case file and report digests and requires
the binary to match the report's CLI digest before launch. It verifies
the original study bytes and full trace digests before taking the final
records, then compares them and their provenance byte for byte with the
reference files. To write a separate reproduction, add
`--out .work/regression-reproduction` with a new directory name. If the
current scientific case definitions have changed, run from a checkout
containing the pinned originals and these archive tools.
