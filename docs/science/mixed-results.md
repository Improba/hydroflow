# What the fixed mixed column reproduces

The [predeclared experiment](mixed-response.md) passed all seven tests
at each of two points. This is a result for a single launch in a linear,
periodic channel with known zero current and shear. The same equations
advance the whole domain. Of 8,192 faces, 1,535 omit the additional
vertical shape coefficient. Both endpoints of the simplified interval
retain it. There are 14,849 active face coefficients instead of 16,384.

## Signal at each point

The [numerical report](../../validation/reports/research/mixed-qualification.json)
retains both score calculations. Each comparison uses all 833 samples
from 120 to 224 s against the continuous two-band reference. A is the
amplitude of **one** band and the pressure scale is rho g A.

| Quantity | At 100 m | At 170 m | Requirement |
|---|---:|---:|---:|
| Right-going peak ratio | 0.999432 | 1.000219 | 0.90 to 1.10 |
| Right-going relative L2 error | 0.071411 | 0.000440 | at most 0.35 |
| Absolute arrival lag, carrier cycles | 0 | 0 | at most 0.125 |
| Difference between maximum depths as a fraction of A | 0.001517 | 0.000117 | at most 0.10 |
| Pressure RMS difference in pressure units | 0.000368 | 0.000020 | at most 0.05 |
| Pressure relative L2 error | 0.063906 | 0.002714 | at most 0.35 |
| Left-going peak as a fraction of A | 0.000332 | 0.001199 | at most 0.03 |

The far point is at the **entrance** to the simplified interval. Its
exit is 256 m from the launch centre. Even at the long-wave reference
speed of 1 m/s the centre would reach that distance after the window.
The full spatial tails are present from launch. These scores cannot
establish accurate transmission through both transitions, let alone
a reflected return. No wall, moving transition or wet front is present.

## Checks before timing

The [native solver](../../scripts/research/mixed/main.rs) and a
[separate sparse solution](../../scripts/research/mixed_oracle.py)
started from independent energy minimizers with prescribed top discharge.
The largest scaled discrepancy in the independent checks was below
4.35e-13, including stationarity. Every saved pressure was checked
against the evolving reference and a separate solve from the saved
elevation. The [weak equations](../../scripts/research/mixed_audit.py)
were checked at every step, including the two transitions and the seam.
No scaled residual exceeded 1.09e-13. Relative energy drift was below
8.8e-15 and normalized mass drift below 2.0e-17. The limit was 1e-10.

The [independent signal replay](../../scripts/research/mixed_score.py)
agreed within 7e-15 on all ten histories in scaled units. It includes
the mean, Nyquist term and frequencies outside the launch spectrum.
The latter are present in the mixed trajectory. Restricting observations
to the 111 initial modes would discard part of the computed response.

All five small controls passed. Each small mixed layout rejected 21
injected faults, including 16 trace mutations and five reference checks.
The executable refused 18 invalid current or shear invocations before
writing predictions. All 44 signal controls passed. The original four
uniform runs were reproduced. The new uniform controls agree with those
decisions. One coefficient fails near and passes far. Cubic passes both.

An initial attempt at `8ce1203` stopped before simulating the mixed
case. The output directory and executable shared a name. The corrected
[qualification driver](../../scripts/research/measure_mixed.py) names
both executables separately. The complete run used a fresh archive,
unchanged physical inputs, thresholds and scoring. Both attempts,
the audit arrays, native outputs and histories are retained outside Git.

## Cost against the qualifying uniform cubic

**The mixed implementation misses the cost requirement.** Its
[paired timing record](../../validation/reports/research/mixed-cost.json)
shows no wins in five rounds. The median wall ratio was 5.719 against
the limit of 0.90. Four strict wins were required. Retain the uniform
cubic for this joint request. Stop this trial without changing the layout.

| Order | Mixed (s) | Cubic (s) | Mixed / cubic |
|---|---:|---:|---:|
| Warm-up, mixed first | 5.670 | 1.012 | excluded |
| Mixed first | 5.692 | 0.991 | 5.741 |
| Cubic first | 5.695 | 0.996 | 5.719 |
| Mixed first | 5.647 | 0.994 | 5.684 |
| Cubic first | 5.640 | 0.999 | 5.647 |
| Mixed first | 5.677 | 0.993 | 5.719 |

The coefficient count fell by 9.37%. Cost depends on how those
coefficients are solved for. The [uniform implementation](../../scripts/research/cost/factor.rs)
uses fixed-size blocks and reflection symmetry. The
[mixed implementation](../../scripts/research/mixed/factor.rs) uses
bordered band Cholesky and an additional constrained solve at launch.
The comparison covers both complete implementations. It does not isolate
the cost of a transition or establish a lower bound for other algorithms.

Independent review approved the numerical evidence first. The reviewer
of the [timing driver](../../scripts/research/time_mixed.py) rejected
a polling wait that could round up elapsed time before any trial was
timed. A blocking wait with a separate deadline alarm replaced it. The
new freeze at `7e46659` passed independent review. Normal exit, timeout,
decision boundaries and payload mismatch checks ran separately.

The timing driver used `--prepare` then `--run` on CPU 12 with the same
verified binaries, including the original Q12-E cubic. Both phases used
the verification directory, its receipt digest, the clean timing revision,
an eligibility review and a fresh timing archive on the same filesystem.
The run additionally required the written decision bound to the freeze
digest. No other HydroFlow campaign or compilation ran during timing.
All twelve outputs matched the verified bytes and work ledgers for their
respective methods, including 352,532,488 bytes of output per invocation.
No attempt was replaced. The public receipt retains the work per method,
per-invocation hashes, times, load, memory and the raw record digests.
Local paths, file identities and unique machine identifiers stay private.

### A symmetry of this particular interval

This is a post-trial algebra check. The uniform code pairs face j with
8191 − j. That permutation changes the mask at 2,430 faces, so its
factorization cannot be reused directly. A different reflection does
preserve this interval. On the cyclic grid take

    R(j) = 6976 − j mod 8192        on faces,
    S(i) = 6975 − i mod 8192        on cells.

R exchanges faces 2721 and 4255 and fixes 3488 and 7584. It preserves
the retained basis at every reflected face. Write P for its permutation
on native coefficients and C for the cell permutation. Each oriented
difference reverses, so Cᵀ B P = −B. The two derivatives in each
kinetic product have cancelling signs, hence Pᵀ M P = M. Thus both
M and M + (dt/2)² Bᵀ B commute with P. The constrained launch has a
prescribed discharge that need not be symmetric. Both symmetry sectors
are needed for arbitrary right-hand sides.

One fixed face has one coefficient and the other has two. The 14,846
other coefficients form 7,423 pairs, giving dimensions 7,426 and 7,423
for the even and odd solves. The [operator check](../../validation/reports/research/mixed-symmetry.json)
uses the archived face mask and the independent quadrature matrices.
Run the [check](../../scripts/research/mixed_symmetry.py) with
`mixed/audit/mask.bin` from the numerical archive as its only argument.
Each reported matrix residual is a maximum absolute entry. This
identity does not reduce the total number of unknowns, predict a speedup
or change the cost decision. No modified solver was timed.

## Reproduction and limits

The qualification used a clean checkout at `e4bf78c`, rustc 1.93.1,
Python 3.12.3, NumPy 2.6.0 and SciPy 1.18.1. The archived command below
uses the original fixed deadline. The driver refuses a new trial after
that deadline. Preserve the existing receipt for independent inspection.

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
taskset -c 12-15 nice -n 10 python3 -IB scripts/research/measure_mixed.py \
  --pin "$(git rev-parse HEAD)" --deadline 1798826760 --archive .work/full-e4bf78c
```

The [earlier bound](transition-results.md) remains too loose. This
direct response gives no general error estimate and supplies none of
the missing regional budgets or wall evidence for U4. Its rejection
stands. U5 stays deferred and the production equations are unchanged.
