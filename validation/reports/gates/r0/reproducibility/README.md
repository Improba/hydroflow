# L07 input replay and L08 final-state identity

These draft contracts resolve the input and byte-order questions raised in the
[corpus review](../corpus-review/README.md). [Results](results.json) were emitted by
the standalone [control runner](verify.py). Run from the repository root with
Python 3.11 or later:

```sh
python3 validation/reports/gates/r0/reproducibility/verify.py |
  diff -u validation/reports/gates/r0/reproducibility/results.json -
```

## L07 deterministic random beds

[Case parameters](../../../../cases/l07-robustesse/case.toml)

Version `lcg32-grid-v1` uses unsigned integer arithmetic. Initialize the stream
once to the case's `random_seed`. Each word advances
`s = (1664525 * s + 1013904223) mod 2^32` and returns the new `s`. Generate the
draws in increasing order from index zero. Within each draw, visit rows of
increasing `y`, and cells of increasing `x` within each row. The axes start at
zero at the low-coordinate wall corner, with centers at `(index + 0.5) * dx`
or `(index + 0.5) * dy`. Consume six words per cell, including anchors and dry
cells. Never reset between draws or resample. Cell geometry is uniform. The bed
and Manning coefficient are piecewise constant per cell.

| Word | Integer mapping before anchor overrides | Physical value |
|---|---|---|
| 1 | `bed = s >> 29` | `z = bed / 4` m |
| 2 | Dry if `s < 2^30` | Dry depth is exactly positive zero |
| 3 | `depth = 1 + (s >> 23)` when wet, otherwise 0 | `h = depth / 1024` m |
| 4 | `u = (s >> 22) - 512` | `u_x = u / 256` m/s |
| 5 | `v = (s >> 22) - 512` | `u_y = v / 256` m/s |
| 6 | `n = 15 + floor(66 * s / 2^32)` | `n / 1000` s/m^(1/3), rounded to nearest binary64, ties to even |

The bed, depth and velocity use exact dyadic conversions. Perturbations come from
one reproducible pseudo-random stream. They do not model terrain statistics.

In row zero, impose the following anchors after consuming the six words:

| x | Override in integer ticks |
|---|---|
| 0 | `bed = 0`, `depth = 0` |
| 1 | `bed = 7`, `depth = 1`, `u = 256`, `v = -256` |
| 2 | `depth = 512`, `u = -256`, `v = 256` |

For every dry cell set both velocity ticks to zero and set `h = qx = qy = +0.0`.
For wet cells initialize conserved discharges as `qx = h * u_x` and
`qy = h * u_y`. This yields a bed step, both velocity signs on both axes,
and a strictly positive initial volume in every draw. From the two wet anchors
alone, `V_0 >= (1 + 512) / 1024 * dx * dy`. The least wet depth exceeds the
case's dry-depth cutoff.

To replay a draw, supply the seed and zero-based draw index. Consume or advance
past `6 * cells_x * cells_y * index` words before its first cell. Record the
case digest, generator version, seed, draw index and input SHA-256 with any D1
failure. The input digest covers the integer tuples in generation order,
one packed little-endian tuple `(u8 bed, u16 depth, i16 u, i16 v, u8 n)`
per cell without a header, where `n` is the integer Manning tick. The corpus
digest uses all draw payloads in sequence. Archive the failing step and
cell index if available.

The runner independently enumerates selected inputs using random access by affine
map exponentiation and rational conversion. Eight cells in each draw
cover the anchors, row and draw boundaries and the interior. All cells are checked for
ranges and each draw is checked for its anchors' guaranteed properties. A second
full generation checks replay. Seed changes, removal of either dry or wet cells,
dry momentum, one-sided velocity, out-of-range Manning, and a flat bed trigger
their respective rejection checks.

In D1 evaluate metrics on step zero and every completed update through step 2000.
A partial trajectory or nonfinite state is a failure and supplies no volume
verdict. Missing output cannot replace a completed step. Include deliberately
negative depth, nonfinite momentum and nonconserving updates when testing the
D1 metric reductions. The runner generates inputs and exercises input checks.
It neither integrates trajectories nor supplies a numerical tolerance.

## L08 canonical final-state bytes

[Case parameters](../../../../cases/l08-identite-fils/case.toml)

Use A11's setup, including geometry, initial cell averages at time zero,
cell-center bed, no friction, final time, precision, CFL, dry cutoff and
scheme. The draft pins SHA-256 of the entire A11 case file as committed bytes,
its initializer module, and through the A11 case file its declared reference
CSV. At the final R-B2 freeze, recompute the case and initializer digests from
the final bytes, verify the A11 case digest equals its entry in
`validation/cases.lock` and regenerate the controls. Bind the initializer and
the canonical input arrays in the D1 run records, so changes in initializer
execution or dependencies cannot silently produce distinct inputs across runs.

Launch independent runs with requested compute worker counts 1, 2 and 8.
A D1 adapter must obtain the effective counts from the engine's initialized
compute pool. Verify the same build digest, A11 case digest, initial inputs,
platform, floating-point environment and numerical options on all runs.
Require successful completion at the exact declared A11 final time for each run.
A missing count, fallback to fewer workers or unavailable count evidence
invalidates the check.

At that final time serialize the engine's conserved `h, qx, qy` state with
`binary64-le-h-qx-qy-row-major-v1`:

1. Visit `iy = 0 .. cells_y - 1` and for each row `ix = 0 .. cells_x - 1`,
   from the low-coordinate domain corner. Include every physical cell and
   exclude ghost cells.
2. Emit the in-memory IEEE 754 binary64 values as consecutive little-endian
   words `h, qx, qy` for each cell. Preserve sign, subnormal and signed-zero
   bits. Use no rounding, normalization, header, metadata, or padding.
3. Require exactly `24 * cells_x * cells_y` bytes. Check all values for
   finiteness. Any NaN or signed infinity fails validation before comparison,
   even when its bit pattern matches in all runs.
4. Calculate SHA-256 on the resulting bytes for the run report. Compare the
   2- and 8-thread bytes to the 1-thread bytes and count differing runs.
   The draft's existing target is zero.

The runner verifies known bytes for two synthetic cells. It then uses
A11-shaped synthetic buffers and accepts equal buffers, detects a signed-zero
change and two simultaneous mismatches, and rejects altered A11 bytes, invalid thread counts, changed runtime
metadata, a truncated buffer and shared nonfinite payloads. Runtime metadata
are synthetic. This evidence exercises the comparator and does not establish
bitwise reproducibility of the future engine. Both cases remain drafts pending
independent review and the R-B2 freeze.
