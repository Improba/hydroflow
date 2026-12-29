# Verification before the first hydraulic run

Agent verification on the reference machine, at the clean revision in the
[measurement log](../../../measurements.jsonl). The three samples for each
method have matching report digests. The log records the temporary artifact root
at measurement time. The retained files here use the same stem and sample number.

| Samples | Method | Interpretation |
|---|---|---|
| [smoke](smoke-1.json), [2](smoke-2.json), [3](smoke-3.json) | Wrapper, including the build check | Unsupported cases skipped |
| [xtask](xtask-1.json), [2](xtask-2.json), [3](xtask-3.json) | Direct verifier | Same skips without the wrapper check |
| [control](control-1.json), [2](control-2.json), [3](control-3.json) | False capability set scoped to the verifier | Every ready smoke case fails as intended |

The CLI ran the synthetic model. The verifier measured archive deviations from a
zero field to exercise threshold comparisons. The trace checks used separate
fixtures and injected faults including a temporary violation between saved frames.
No hydraulic model, reference comparison or solver speed is qualified here.
Real study and metric adapters must accompany each new capability.

## Replay

From a clean checkout of the measured commit with locked dependencies available,
build the normal binaries and the instrumented worker separately. On Linux run

```sh
export CARGO_PROFILE=ci
scripts/validate.sh smoke
cargo build --frozen --profile ci --target-dir .work/measure/profile \
  -p hydroflow-cli -p hydroflow-app --features hydroflow-app/measure-output
python3 -B scripts/measure_runner.py >.work/measure/current.json
python3 -B scripts/check_smoke.py
```

The supervisor requires rejection of the negative controls. A standalone
`target/ci/xtask control-smoke --cli target/ci/hydroflow` returns 1 for the
intended failures. Its report is separate from the scientific profile.
A preliminary replay during source edits failed the build fingerprint check.
It was excluded and repeated on the clean revision. Direct runs lack wrapper
attestation. The [standard report](../../../standard.json) is a rolling record.

Archive time includes setup, compression, checks and publication. RSS is a
process high-water mark with fixed overhead. Neither measures the cost of the
future solver in isolation. The measurement script is local only.
