# Cost of the distant request

The [analytical trial](spacing-results.md) qualified one coefficient
at the far probe only. Does the same split survive numerical propagation,
and is one coefficient measurably cheaper there? This is a uniform
comparison. It cannot measure a saving on the joint request.

## Fixed numerical experiment

Keep the entire [two-band protocol](packet-spacing.md), including the
continuous Airy target, 111 positive modes, unit parameters, known zero
current and shear, single-band scales, times, point probes and seven gates.
Use the [staggered midpoint scheme](region-protocol.md) on the periodic
512 m domain with h = 1/16 m and dt = 1/32 s. Use 8,192 cells, 7,168
steps and 1,793 saves, every fourth step including launch and 224 s.
Score the last 833 saves, from 120 s. No grid or window search.

Run one, reduced, cubic and quintic uniformly. Use the same binary64
physical-space direct solver, with one cyclic factorisation for the
midpoint and one for the endpoint acceleration used in bed pressure.
Use harmonics only to initialise. Save time, then all cell elevations,
cell discharges and bed pressures as little-endian binary64 at every save.
Keep the [native output order](cost-protocol.md#freeze-before-timing).
Reject missing or unsupported shear before creating output.

For a mode of amplitude a and wavenumber k, put

    z = kh/2,  S = sin(z)/z,  C = cos(z),  κ = 2 sin(z)/h,
    c = sqrt(tanh(k)/k).

Launch elevation aS at cell centres and discharge aSc/C at faces, with
phase measured from x = 10 m at each location. The adjacent-face mean
recovers aSc. Multiply face discharge by the unit-discharge minimiser f
of M = K + κ²G, with first coefficient one. K and G are the derivative
and value Gram matrices in the [same spaces](reduced-column.md).
For one coefficient the vertical function is y, the height above bed.

## Independent solution and measurements

Integrate the matrices and profile integral I by six-point Gauss
quadrature independently of the physical-space code. Since Mf = R e₀
with R = fᵀMf, the face discharge amplitude Q and cell elevation E satisfy
dQ/dt = −iκE/R and dE/dt = −iκQ. The midpoint step rotates through
φ = 2 atan(dt κ/(2√R)). Write u = cos(nφ), v = sin(nφ) at step n.
The exact discrete cell amplitudes relative to launch are

    E = aS (u − i√R c v/C)
    q = aS (c u − iC v/√R)
    p′ = (1 − κ² I/R) E.

Use endpoint pressure. Both propagation directions are required.
Reconstruct all native cells from these modes. Check the initial face
profiles separately in an untimed diagnostic including the periodic seam.

Recover point histories from the saved cells by real Fourier interpolation.
For each nonnegative frequency use the actual cell origin h/2, divide all
three fields by S once and evaluate at x = 100 and 170 m. Never divide
the saved discharge by C. Use every resolved mode, including the mean
(S = c = 1). Count the real Nyquist coefficient once as a cosine relative
to the cell origin. Count the mean once and all interior frequencies twice.
Use physical c for the directional split. Audit the mean and Nyquist
against zero. Apply [the frozen scorer](../../scripts/research/spacing_scoring.py)
to these histories and compare against an independent evaluation on the
111 analytical discrete modes with the same continuous Airy target.

## Stop before timing on failure

Freeze this design before numerical evaluation. Reproduce the analytical
report first. Require finite binary64 fields, exact record sizes and times,
the specified work counts and errors at most 1e-10 in single-band units
on all saved native cells, initial face coefficients, recovered complex
launch-band amplitudes and ten probe histories. Require matching gates,
including failures. Exercise off-probe corruption, a half-cell shift, a
missing propagation branch, pressure at the wrong time, bad time stamps,
truncation and invalid shear. Missing or inconsistent evidence means
abstain. Preserve mistakes and failed gates.

Require one to fail near and pass far and at least one same two-coefficient
choice to pass both. Stop on any other pattern without adjusting the
experiment. Require independent review before scoring and before timing.

## Paired cost rule

Follow the [native timing conditions](cost-protocol.md#schedule-and-verification)
on logical CPU 1, including full startup and output, with all external
checks outside the clock. Freeze the reviewed code, compiler, host,
executable and input digests before timing. Use the Rust 2024 edition,
rustc 1.93.1, `-O -C codegen-units=1`. Run one warm-up per space in
one, reduced, cubic, quintic order. Then use that order for the first of
five rounds, rotating one position left each round. Keep all receipts.
Require every timed output digest and work count to equal the verified
untimed counterpart. Never replace a slow run or a failed trajectory.

For each other space meeting the **far** request require the median of
the five paired one-to-comparator wall ratios ≤ 0.90 and a strict win in
at least four rounds. Report near and joint eligibility separately and
retain all timings. A missing comparison, dominant interference or expiry
of the two-day limit means abstain. A missed threshold stops the trial.
Even a win leaves [U4 rejected and U5 deferred](../plans/adaptive-physics.md#cost-of-the-far-request).
No transition, regional saving or deployment decision follows.

## Reproduce the untimed comparison

Use a clean checkout of the recorded measurement revision and an empty
destination on Linux with Python 3.12.3, NumPy 2.6.0 and Rust 1.93.1.
Allow 2 GB for the native verification files. Run these commands from
the repository root before any time comparison.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
mkdir -p .work
rustc --edition 2024 -O -C codegen-units=1 -Dwarnings --test scripts/research/cost/main.rs -o .work/wave-tests
.work/wave-tests
python3 -I -B scripts/research/measure_distant.py --pin "$(git rev-parse HEAD)" --archive .work/qualification
```

The [driver](../../scripts/research/measure_distant.py) saves
`qualification.json` with source and executable digests, including failed
checks when available. The [auditor](../../scripts/research/check_distant.py)
compares the solver with the [independent solution](../../scripts/research/distant_oracle.py)
and [complete spectrum](../../scripts/research/distant_observations.py).
Retain the archive outside version control. Require a complete record,
the qualifying pattern and written review before any timing run.
