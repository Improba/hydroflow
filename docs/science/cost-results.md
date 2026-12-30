# Where two vertical coefficients save time

The reduced column saves **28 to 30 percent** of elapsed time against
the quintic on the higher and crossing packets. The cubic fails the
return signals on those two packets. Where the cubic qualifies, the
reduced column costs about the same and loses some accuracy. The
[predeclared rule](cost-protocol.md#decision-per-request) therefore
**rejects a general saving** while identifying two useful uniform cases.

## Results

The [complete measurements](../../validation/reports/research/cost-results.json)
include both configurations of the channel. O is periodic. W has two
reflecting walls. Times are medians in milliseconds, including setup
and all saved fields. Ratios are medians of five paired ratios, so
dividing the displayed times need not reproduce them. Parentheses
give the number of rounds in which the reduced column was faster.

| Packet | Channel | Cubic | Quintic | Reduced | Reduced / cubic | Reduced / quintic |
|---|---|---:|---:|---:|---:|---:|
| Lower | O | 94.795 | 133.045 | 94.951 | 1.005 (1) | 0.715 (5) |
| Lower | W | 80.532 | 112.473 | 80.459 | 0.992 (3) | 0.714 (5) |
| Higher | O | 147.502 | 208.931 | 147.246 | 0.998 (4) | 0.704 (5) |
| Higher | W | 123.771 | 174.362 | 124.833 | 1.014 (1) | 0.717 (5) |
| Crossing | O | 134.126 | 186.910 | 133.945 | 0.999 (4) | 0.711 (5) |
| Crossing | W | 114.329 | 162.257 | 114.807 | 1.002 (2) | 0.710 (5) |
| Original regression | O | 86.539 | 121.151 | 86.371 | 0.999 (4) | 0.712 (5) |
| Original regression | W | 75.001 | 105.256 | 75.024 | 1.000 (2) | 0.713 (5) |

The cubic ratios on the higher and crossing packets are descriptive
only. A qualifying comparator must pass both geometries. On the lower
packet and the separate original regression the cubic qualifies. All
four comparisons against that cubic miss the required 10 percent saving.
The [earlier signal results](reduced-results.md#what-the-probes-measured)
explain why the cubic remains relevant.

Run on one logical CPU of the Core Ultra 7 155H at the recorded
powersave setting. The 120 scored invocations wrote 7,209,627,000
bytes. Peak resident memory ranged from 2,564 to 3,196 KiB excluding
the system page cache. Combined child CPU time exceeded 98 percent of
elapsed time on 119 runs. The lower W cubic with 90.09 ms elapsed and
84.12 ms of CPU time remains included. Its paired ratio was 0.919,
still above 0.90. No round was replaced. These measurements describe
this implementation on one machine with warm caches.

## Calculation and cross-checks

Commit `e66564d482aaa587a9c76b6a27808a579acd2a8d` fixes the
[solver](../../scripts/research/cost/main.rs), [protocol](cost-protocol.md),
[measurement driver](../../scripts/research/measure_cost.py) and
[checker](../../scripts/research/check_cost.py). Both two-coefficient
columns execute the same compiled path with a different value of λ.
The three-coefficient version uses the same algorithm with larger blocks.

The [launch](../../scripts/research/cost/launch.rs) recovers the face
discharge from the prescribed Airy cell average and minimises kinetic
energy per harmonic. This requires no global launch solve. With
`s = dt/2`, the acceleration at each step satisfies

    (M + s² BᵀB) a = Bᵀ(η − s B ψ).

Update elevation with the divergence of `ψ + s a` and add `dt a`
to the face state. Each save uses a separate solve `M a = Bᵀη`
at the saved time to recover bed pressure. The [block elimination](../../scripts/research/cost/factor.rs)
factors the two global operators at setup. Wall faces have zero
discharge and shape. On the periodic grid, reflection of face i to
n − 1 − i commutes with the cyclic operator. Each global solve includes
both parity systems on half grids and recombines all faces. Neither
propagation direction is discarded.

- The reviewed Q12-R report reproduced byte for byte before timing.
  Nine missing or unsupported shear inputs were refused before output.
  The two direct Rust tests check arguments, equilibrium, wall and seam
  behaviour, record layout, solve counts and nonfinite profile rejection.
- The 24 warm-up traces retain 1,441,925,400 bytes. Each of the five
  subsequent runs per configuration produced the same file digest,
  work counts and length. Every native grid and time sample was checked.
  The maximum difference from the Fourier replay was below `8.73e-13`
  in wave scales. Independent probe errors stayed below `8.06e-13`.
  Both limits were `1e-10`. All six higher and two crossing cubic
  signal failures were preserved.
- Every trace rejected five injected faults covering a late off-probe
  elevation, final pressure, time, truncation and a nonfinite value.
  The paired decision checks cover the inclusive ratio boundary, strict
  win count, a second qualifying comparator and a single-geometry miss.

## Replay

Use a clean checkout of the pinned commit and the
[reference Python environment](region-results.md#checks-and-reproduction)
on the reference machine. Keep other builds and campaigns stopped.
Use a fresh archive directory. Timings and machine observations vary.

```sh
mkdir -p .work
rustc --edition 2024 -Dwarnings --test scripts/research/cost/main.rs -o .work/unit
.work/unit --test-threads=1
python -I -B scripts/research/measure_cost.py --archive .work/trial \
  --pin e66564d482aaa587a9c76b6a27808a579acd2a8d
```

Read `.work/trial/results.json`. A completed comparison can reject
the saving. Preserve the receipts, native warm files and earlier replay
alongside it. Only the generated report is versioned.

## What this changes

The cheapest tested qualifying uniform representation already uses two
coefficients on these requests. A cubic to reduced switch keeps that
same count. Adding quintic faces lacks a demonstrated accuracy need
on these packets. There is no case here for another fixed region
with these choices. Before a new local trial, identify an output that
actually needs more detail in part of the domain and a cheaper
representation elsewhere. Freeze the independent challenge first.

The setting remains linear, flat, fully wet and at known zero shear.
The adverse bed slope at κ = 6, the [U4 failure](patch-trial.md)
and all laboratory and nonlinear limitations remain. No automatic
selection, production solver, GPU scaling or U5 activation follows.
