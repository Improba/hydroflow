# CPU agreement controls before the device trial

The [frozen limits](../../../../docs/science/device-agreement.md) now
have [17 CPU references](cpu-oracle.json). The [comparison report](oracle-etendu.json)
is a CPU self-comparison in binary64. It checks all six standard cases
and the eleven additional extended cases, including physical invariants
and balance residuals. The separate standard run also passed. No device,
library or single-precision result is claimed.

## Reference provenance

- At `02f0c63` the exporter used the unchanged D1 study constructors,
  the D1 lock and the plain [D5-1 release executable](cpu-timing.json)
  from `24a2809`. The [historical check](oracle-history.json) independently
  regenerated the full accepted-step traces of all twelve synthetic cases
  inherited from [D1](../d1/evidence/etendu.json). Their digests, step
  counts and the bytes at every selected save matched. L02 carries
  each endpoint into the following interval. Its original digest covers
  the ordered concatenation of the 100 interval digests in hexadecimal.
- The additional high-datum lake is a new precision control. It has no
  historical trajectory. The binary64 run passed the lake guards.
- The four delivered studies reuse the verified plain archives from
  [D5-1](cpu-results.md). The importer checks the requests, manifest,
  D2 diagnostics, warnings, file inventory and field digests. Both bridge
  requests used one worker. Both gorge requests used 22. Cell order is
  reversed along the north axis when importing the product arrays.
  Reconstructing q from h and velocity includes one floating-point product.

## Adverse controls

The [control report](oracle-controls.json) retains two successful
comparisons, five numerical failures and six evidence refusals. Moving
water between neighbouring lake cells left the total volume unchanged
but exceeded the local depth limit. A much smaller change passed.
A broad depth bias failed the mean gate while meeting the maximum gate.
Other controls reverse a discharge, add inactive momentum, shift or
omit a sample, mislabel the target and damage inputs or digests.
A deliberately failed gate is required for these controls to succeed.

## Reproduction on the reference host

Use Python 3.12.3 with NumPy 2.6.0 and Rust 1.93.1. Start in a clean
checkout with the two registered L02 initial fields under `.work/thacker`.
The [basin generator](../../../../scripts/generate_basin_references.py)
documents the offline prerequisites. Set `CPU` to the preserved plain
HydroFlow CLI and `RAW` to the verified D5-1 raw directory containing
the original protocol, report, requests and run stores. These large
local artefacts are outside Git. Their exact digests are required.
A rebuild or a new measurement with changed receipts needs a separate
reviewed freeze. Never replace the pins to admit a candidate.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
cargo build --offline --locked --profile ci -p xtask
python3 -I -B scripts/research/device_agreement.py reference \
  --xtask target/ci/xtask --cli "$CPU" --scaling "$RAW" --output .work/reference
cmp .work/reference/pins.json validation/reports/gates/d5/cpu-oracle.json
python3 -I -B scripts/research/oracle_history.py "$CPU" .work/reference .work/history.json --jobs 6
for profile in standard etendu
do
  python3 -I -B scripts/research/device_agreement.py compare \
    --reference .work/reference --candidate .work/reference --profile "$profile" \
    --target cpu --precision f64 --report ".work/$profile.json"
done
python3 -I -B scripts/research/oracle_controls.py .work/reference .work/controls.json
for suite in scripts/research/test_oracle_*.py
do
  python3 -I -B "$suite"
done
```

The historical check distributes independent cases across up to six
workers. Each solver keeps its original thread count. Comparison outputs
and the reference destination must be new.

## Submitting a candidate

The [comparator](../../../../scripts/research/device_agreement.py)
accepts a directory with `manifest.json` and one `<key>.npy` per case.
Use the CPU manifest as the schema. Identify the actual target
(`cpu` or `gpu`), compute precision (`f32` or `f64`), source commit,
executable SHA-256, matrix SHA-256 and case dictionary. Each entry
identifies the same input and, for L02, schedule digests. Supply the actual
array SHA-256, geometry, gravity, dry threshold, times, accepted steps
and boundary balance using the names in the reference metadata.
Store C-contiguous little-endian binary64 SI arrays ordered by time,
component (h, qx, qy), south-first row and west-first column. Convert
single-precision output only after computation. Match the exact requested
physical times or the prescribed accepted-step indices.

Use `compare` as above with the actual candidate, target, precision and
a fresh report. Exit 0 means the supplied fields meet the selected
agreement gates, 1 means numerical failure and 2 means invalid evidence.
The device runner must independently record hardware identity, build,
commands and execution failures. An archive label alone cannot establish
that hardware ran. Retain every refusal. The D1 exceptions, absent valley
comparison and unmeasured CAP-1 targets remain open.
