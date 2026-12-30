# Product execution on CPU and CUDA

At `cda8b0a4da994e9a45fc34d9985b3c78e8b5958c` both [launch paths](../../../../docs/guides/cuda.md)
pass the [execution protocol](execution-protocol.md). **Use the CPU for the
gorge.** The GPU completed the same study within numerical tolerances
and took longer in both orders. Keep F-EXE-009 in progress.

## From request to published archive

[Measured runs](execution-gorge.json) include CLI start, validation,
worker launch, CUDA probe and setup where requested, all diagnostics,
31 frames, archive publication and terminal CLI response. Drain time and
post-run verification are separate. One request ran at a time on the same
six physical cores of the Core Ultra 7 155H at niceness 10. Only the worker
count changed from the pinned 400 by 600 gorge input. The GPU was a
GeForce RTX 4070 Laptop with NVRTC 12.8 and binary64 arithmetic.

| Order | CPU (s) | CUDA (s) | CPU / CUDA |
|---|---:|---:|---:|
| Qualification, CPU first | 64.935 | 104.192 | Excluded |
| Pair 1, CPU first | 74.254 | 110.018 | 0.675 |
| Pair 2, CUDA first | 80.647 | 124.217 | 0.649 |

All six exceeded the 60 s example budget. A passing agreement flag
means valid observations within the [frozen limits](agreement.md).
All six studies used the same resolved digest and took 30,383 steps
to simulate 1,800 s. The largest saved GPU depth difference against the
CPU reference was 1.8762 micrometres, below 0.001 m. No dry
mask differences were observed. Approximate outflow and backflow still
require engineering review. Both warnings and their onset times were
checked. These comparisons establish agreement on the same equations
and boundary assumptions. They cannot establish accuracy against nature.

The [solver timing](driver.md) excluded host diagnostics. In the product,
[every accepted state](../../../../accelerators/cuda/src/main.rs)
and the initial state go to the common host observer. With one 32-byte
row per cell this implies 30,384 × 240,000 × 32 = 233,349,120,000
bytes of full grid transfers alone. This is a byte count inferred from
the implementation. It does not isolate elapsed transfer time. Saving
only scheduled frames would miss peak values and stop decisions.
Test lossless transfer reduction separately. Keep the CPU default and
the [production capacity limits](valley.md). No measurement establishes
whole-valley acceleration, CAP-1, or exhaustion of one node. Real
cluster and rented GPU trials were not run.

## Product checks

The [20 controls](execution-controls.json) include six completed R02-x runs,
default CPU, explicit CPU and CUDA on both CLI and HTTP. Each took 154
steps with frames at 0 and 6 s. The archive comparison uses the north-first
grid and restores signed unit discharges from stored depth and velocities.
Reversing the last eastward discharge failed the required maximum norm.
The same input resolved identically across all launches. Every invalid,
repeated, missing, hidden or incompatible target control rejected the
request before queueing. We checked listings, published and active runs.

The [interruption control](execution-restart.json) used a moving 180 s
gorge study. SIGINT after the first 60 s frame stopped the run at 60.332 s.
The original checkpoint remained intact. The launcher refused a hidden GPU
and a simulated changed driver version. Resuming the same build matched all
16 field artefacts, both diagnostic files, final summary and warnings of
the uninterrupted run. Identity distinguishes model and build settings.
It does not distinguish individual boards of the same model.

The first integration found an MCP discovery response above the 128 KiB
budget. The estimate tool now omits repeated field descriptions. A
[regression test](../../../../crates/hydroflow-mcp/src/schema.rs)
compares all remaining constraints. In a separate first native attempt
at `113b26c` the 20 individual controls succeeded, then a script looked up
control names instead of binary filenames in its final digest check.
That attempt remains in local evidence and is excluded from qualification. The reported
run repeated all controls, including executable revalidation.

## Replay

Follow the [installation guide](../../../../docs/guides/cuda.md) from
a clean checkout at the measured revision. Use the same frozen reference,
Python and NVRTC environment as for the software profile. Prepare the
[offline gorge source](../../../../data/examples/reyran/README.md) and set `BASELINE`
to its `baseline.json`. Use fresh output directories on the reference host.

```sh
mkdir -p .work
check() {
    taskset -c 0,1,3,6,8,10 nice -n 10 "$HYDROFLOW_CUDA_PYTHON" -IB "$@" \
        --reference "$HYDROFLOW_CUDA_REFERENCE" --bin-dir target/release
}
check scripts/software/cuda_execution.py --output .work/controls
check scripts/software/cuda_product.py prepare --baseline "$BASELINE" --output .work/product
check scripts/software/cuda_product.py restart --output .work/product
check scripts/software/cuda_product.py run --output .work/product
scripts/validate.sh logiciel
```

Keep the full logs, manifests, archives, per-frame error locations and
raw timing records locally. The public receipts give the observed metrics,
binary digests and raw report digests without local installation paths.

## Clean clone

The [software profile](../../logiciel.md) repeated all 20 controls
in an isolated installation at the measured revision. It also checked
archive replay, local Slurm, isolated cleanup and the existing CLI,
HTTP, MCP and browser workflows. Browser checks here rerun merged
regressions. They do not qualify Studio usage. The six IGN tiles were
checked against the registered source hashes. The local `rapide` profile
passed 24 of 24 ready cases. [Standard](../../standard.json) passed
29 of 29 ready cases. Two drafts remain outside the verdict.
The [next experiment](observation-protocol.md) tests whether lossless
transfers reduce time with all diagnostics retained.
