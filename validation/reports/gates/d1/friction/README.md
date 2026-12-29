# Friction on dry and uneven beds

The engine applies implicit Manning friction at the depth left by transport.
The [input contract](../../../../../docs/contracts/hydraulic-study.md) records
the supplied default, every override and their sources. A user must choose
the coefficients. The synthetic choices below carry no field recommendation.

## What was measured

- [Smoke](smoke.json) includes a circular release on uneven ground under
  uniform roughness (A03). Every depth contributes to the volume check at
  step zero and after each of 500 steps.
- [Rapid](rapide.json) repeats the short cases with additional convergence
  and building checks.
- [Standard](standard.json) includes 200 random beds with dry cells, steps
  and per-cell friction (L07). Every draw starts at the registered anchor
  values. Each trajectory has an initial record and 2,000 accepted updates.
  The verifier checks the three fields for finite values, reduces the
  negative part of depth and sums water volume in fixed row-major order
  with compensation. It retains each maximum drift and its step. It
  releases each binary trace after checking and hashing it.

The [CLI control](../../../../../crates/hydroflow-cli/tests/verification/mod.rs)
compares both momentum equations against a transport-only trace of the same
step. It exercises a default, a rougher zone and a zero coefficient, and
checks that the water depths are unchanged. The [kernel tests](../../../../../crates/hydroflow-engine/src/solver2d/tests/friction.rs)
also exercise stiff and extreme cases. Global conservation alone would
not detect an omitted friction term. Uniform flow, relaxation over a thin
layer and the channel with a jump still require open boundaries.

## Reproduction

Use the source revision inside the reports. Fetch the locked dependencies
and prepare the [basin inputs](../basins/README.md) for the standard profile.
Run one profile at a time.

```sh
export CARGO_PROFILE=release
scripts/validate.sh smoke
scripts/validate.sh rapide
scripts/validate.sh standard
```

The [independent input generator](../../r0/reproducibility/README.md) predates
the final A11 freeze. Its full replay changes only the L08 binding to the
current A11 case digest, from the draft at `8f024b5` to the locked definition
at `1c96633`. The L07 section is identical. Compare its draws with this
archive from the repository root.

```sh
python3 -B validation/reports/gates/r0/reproducibility/verify.py > .work/replay.json
python3 - <<'PY'
from pathlib import Path
import json

root = Path("validation/reports/gates")
expected = json.loads((root / "r0/reproducibility/results.json").read_bytes())["l07"]
assert expected == json.loads(Path(".work/replay.json").read_bytes())["l07"]
cases = json.loads((root / "d1/friction/standard.json").read_bytes())["cases"]
case = next(c for c in cases if c["id"] == "l07-robustesse")
assert case["input_replay"]["corpus_sha256"] == expected["corpus_sha256"]
assert [r["input_sha256"] for r in case["runs"]] == expected["draw_sha256_in_index_order"]
assert len(case["runs"]) == 200 and all(r["steps"] == 2000 for r in case["runs"])
PY
```

## Observations

Source `266c97af1f7e3af832757abee432cdc81382409c` passed 12 smoke, 14 rapid
and 17 standard cases. Ten further standard cases lack a capability and
two drafts carry no verdict. All common metrics and trajectory hashes agree
across profiles and with all 15 previously passing [shoreline cases](../shoreline/standard.json).

- A03 started with 1,259.2 m³. Its compensated volume sum did not change.
- L07 checked 921,600,000 cell updates plus initial states. No depth was
  negative and no conserved component was nonfinite. The maximum relative
  volume change was about 3.85 × 10⁻¹⁶ on zero-based draw 6, step 1,185.
  This check took 184.48 s. The 17 passing case times sum to 253.35 s.
  The draws exercise numerical robustness. They do not sample actual terrain.

A single CI-profile observation took 9.72 s through the [wrapper](smoke-1.json)
and 9.66 s for the [executable](xtask-1.json). The [synthetic control](control-1.json)
is a separate expected failure. The [measurement log](../../../measurements.jsonl)
also records a synthetic worker sample, which cannot measure hydraulic throughput.
The CI profile now optimizes the verifier and math library. These timings do
not isolate their effects from the change in coverage.
