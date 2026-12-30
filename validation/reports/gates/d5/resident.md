# Resident CUDA comparison

On the reference RTX 4070 Laptop GPU, the optional D1 backend passed
all 17 [frozen comparisons](agreement.md). The six-worker CPU replay
and the GPU each passed the six-case subset and the full set. The
[precommitted protocol](resident-protocol.md) applies to commit
`7ff90860ef8f0a63f48e417fa1f49397fff8a65c`.

- [Execution records and paired timings](resident.json) include binary,
  dependency lock, input, field and score digests. The public copy
  omits the physical device UUID. Its original digest identifies the
  restricted raw report.
- [Device scores](resident-scores.json) give each metric, threshold and
  verdict for the full set. [CPU scores](replay-scores.json) check the same
  harness against the frozen oracle. The subset is included in this set.
- The [earlier trial](transport.md) includes the failed arithmetic paths.
  The resident implementation uses NVRTC 12.8 targeting `compute_89`,
  binary64, precise division and square root, no flush-to-zero and
  `--fmad=false`. Both planar and radial basins now pass. Require a
  fresh comparison if the compiler, device or scheme changes.

## Gorge

The 400 by 600 grid took 30,383 steps. The largest saved depth difference
was 1.8762 micrometres against a 1 mm limit. There were no wet/dry
disagreements on this example. The rougher bed variant passed separately.
These are differences from the CPU oracle. Physical accuracy remains
subject to the [model limits](../../../../docs/science/limits.md).

| Order | CPU wall (s) | GPU wall (s) | GPU setup (s) | GPU kernels (s) | CPU / GPU |
|---|---:|---:|---:|---:|---:|
| CPU then GPU | 47.938 | 22.557 | 2.257 | 16.242 | 2.125 |
| GPU then CPU | 52.323 | 21.067 | 0.323 | 16.218 | 2.484 |
| CPU then GPU | 48.877 | 22.660 | 2.268 | 16.240 | 2.157 |

Median paired speedup was **2.157×**. Wall time includes input loading,
device setup, time stepping, synchronization, transfers and flushing the
raw fields. Device events measure kernel time. Do not add these columns.
Process startup, external scoring, product diagnostics, checkpoints and
archive delivery are outside this timing. All repeats reproduced their
own target's qualification field digest. Cross-target agreement is
within tolerance. Small jobs can be slower on the GPU.

In the initial untimed comparison the GPU received 1,962,752,000 bytes
and returned 5,424,093,504 bytes. The host still drives the clock and
boundary data. Per-step summaries accounted for 5,186,013,504 bytes
of the return traffic. Full fields accounted for 238,080,000 bytes.

## Controls and reproduction

Start from a clean checkout at the measurement commit with both locks
cached and the reviewed NVIDIA driver and NVRTC available to the loader.
Set `REFERENCE` to the [D5-2 reference](agreement.md) directory and
`SCALING` to the [D5-1 raw studies](cpu-results.md) directory.
Use a fresh output directory and a Python environment with NumPy.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
taskset -c 0,1,3,6,8,10 nice -n 10 cargo test --frozen --release -j6 \
  --manifest-path accelerators/cuda/Cargo.toml --features cuda \
  -- --include-ignored --test-threads=1
taskset -c 0,1,3,6,8,10 nice -n 10 python -IB \
  scripts/research/resident_comparison.py --pin "$(git rev-parse HEAD)" \
  --reference "$REFERENCE" --scaling "$SCALING" --output .work/matrix
```

The [native tests](../../../../accelerators/cuda/tests/resident.rs)
cover the front entering a dry partial block, retained films, restart,
a stationary clock and rejection of periodic seams. With
`CUDA_VISIBLE_DEVICES=""`, running the same comparison executable with
`gpu a02 "$REFERENCE/inputs/a02.json" "$EMPTY_DIR"` failed with
`CUDA_ERROR_NO_DEVICE` and wrote zero field bytes. No CPU fallback ran.

The CPU remains the default. This test exercises the D1 solver and
sampled output only. Product CLI and API qualification remains open.
No full valley, CAP-1, distributed, site cluster or rented GPU result
follows from this comparison. The adaptive physics hypothesis is
[separate](../../../../docs/plans/adaptive-physics.md).
