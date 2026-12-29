# Momentum cutoff research replay

The [independent agent review](review.md) covers the protocol before execution.
The [approved protocol](protocol.md) fixes the cutoff operators, fault prediction and reductions before execution. L06 remains a draft research case with no acceptance threshold.

From the repository root, use the pinned Python environment for the helper controls. These tests run without the hydraulic executable.

```sh
py=python3
report=validation/reports/gates/d1/cutoff
"$py" -B "$report/test_replay.py"
```

Build the reviewed revision with the CI profile. Supply its source revision as the second replay argument. The output directory must be new. The CLI writes every accepted state for all 23 arms. Reserve several GiB for these raw traces.

```sh
cargo build --frozen --profile ci -p hydroflow-cli -p hydroflow-app --bins
"$py" -B "$report/replay.py" .work/cutoff-replay "$(git rev-parse HEAD)"
```

Each arm retains the submitted JSON, CLI output, binary trace and its result JSON. To regenerate one trace, call `target/ci/hydroflow verify-2d ARM/input.json NEW_OUTPUT_DIR`. The top-level summary identifies the binary and input revisions, helper projection controls and primary comparisons. Each arm records complete accepted times, inactive-cell counts, signed volume changes, raw and effective initial field hashes, and the final output field hashes. Hashes of individual fields cover row-major little-endian binary64 values. The effective bed is the static raw input bed. The initial suppression counts are per momentum component. Ritter's final longitudinal discharge is stored by row, ordered upstream to downstream in either orientation.

Failed CLI calls or malformed traces are recorded by arm. Missing errors propagate to an unavailable spread. A fault ordering can be inconclusive. Exact deterministic comparisons use hashes of the complete trace. A nonzero process exit identifies missing or invalid arm evidence or a failed repeat/ignored-setting comparison. The stored-state checks do not expose intermediate reconstruction or momentum-source operations. Independent matched-cutoff evidence and review remain necessary.

## Results and limitations

Agents verified the protocol and source-file digests, ran the helper tests and
replayed the [23 arms](summary.json) using the technical CLI built from
`dc0715a1409ab9de1dbcf6ca858d4382806be0fa`. Only the external verification
adapters were still being developed in parallel. They do not participate in
this replay. The coordinator checked every raw trace and study hash against
the retained result before cleanup.

- [Ritter, longitudinal](nominal_ritter-x_0.001/result.json) and
  [transverse](nominal_ritter-y_0.001/result.json) show strong sensitivity.
  The largest relative change of the integrated depth error is about 516%
  of the baseline error. The 1 mm cutoff is one fifth of the initial 5 mm
  reservoir depth. This percentage concerns the error, not the water depth.
- The [Thacker comparison](nominal_thacker_0.001/result.json) gives a maximum
  relative change of about 1.30% in the same experiment. See the [summary](summary.json)
  for the three errors per family and the signed changes. The planar values
  differ from the historical research oracle. The present run explicitly
  projects the initial momenta and includes the neighbouring bed-source branch.
  No cause for the difference has been isolated.
- The oversized [x](fault_ritter-x_0.01/result.json) and
  [y](fault_ritter-y_0.01/result.json) faults increased the error beyond the
  nominal range and reduced the volume downstream in both directions. Repeats
  and deliberately ignored settings reproduced the baseline traces exactly.

These measurements concern the stated synthetic grids and convention.
An independent matched-cutoff solver comparison remains open. Do not select
an operational cutoff or promote a case from this experiment.
