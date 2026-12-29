# Single-thread wet-bed verification

Agents replayed the [frozen cases](../../../../cases.lock) through the technical
CLI on the reference machine. The hydraulic engine was written in a clean room.
Separate agents generated studies, checked the full binary64 traces and reduced
the independent reference errors. The model uses [these numerical rules](../../../../../docs/architecture/adr/determinism.md).
No case, reference or threshold changed.

| Evidence | What it checks |
|---|---|
| [Smoke](smoke.json) | A01 equilibrium at every update, A04 reflections and transposition, both A05 checks, both A12 orders and all three L10 fields |
| [Rapid](rapide.json) and [standard](standard.json) | Same metrics and matching study and trace hashes across all 15 runs. Unsupported cases skipped, drafts excluded |
| [Timing change](delta.json) | Change in median wall time from the [runner measurements](../../../measurements.jsonl) when enabling these cases |
| [Wrapper](smoke-1.json), [2](smoke-2.json), [3](smoke-3.json) | Local wall-time samples with build input verification |
| [Direct](xtask-1.json), [2](xtask-2.json), [3](xtask-3.json) | Executable-only comparison without wrapper attestation |
| [Controls](control-1.json), [2](control-2.json), [3](control-3.json) | Deliberate synthetic failures, separate from the real runs |

The agent compared the study hashes, complete trace hashes and metrics across
profiles and both sets of timing samples. Report digests match the measurement
log. Its dummy throughput, memory and output fraction still concern synthetic
work. The elapsed time difference includes build and host variation.
No runtime guarantee follows from these samples.

## Replay

Use the source commit named by the reports, with dependencies already fetched.
Run `CARGO_PROFILE=ci scripts/validate.sh` once for each profile above.
For the instrumented measurements follow the [runner procedure](../runner/README.md).
The [software profile](../../../logiciel.md) still checks synthetic interface parity.

The verifier rejects incomplete traces and includes temporary errors even if
the final field recovers. The synthetic controls exercise rejection paths.
They cannot establish detection of every possible incorrect solver.

Only frictionless, entirely wet studies with mirror walls are covered.
The smooth wave does not test the future adaptive estimator or justify a
guarantee at shocks. The product workflow still uses synthetic runs.
