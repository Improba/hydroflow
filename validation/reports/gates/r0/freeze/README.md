# R0 independent threshold decisions

On 29 December 2026 the following reviewers approved the indicated definitions
for collective registration before any engine result. They checked format,
parameters, references, classification and thresholds in separate contexts
without the authors' conversation. Each had a restricted evidence packet.
This is the coordinator's record of their written decisions. They checked
archived solver outputs and performed independent reductions. They did not
rerun all external solvers. A limit is a prospective test of the future engine.

| Scope and source | Independent reviewer | Reviewed revision | Decision and challenge |
|---|---|---|---|
| [13 exact cases](../invariant-freeze/README.md) | GPT-6.3 Astra | `770d095b` | Accept 29 caps including 5 mandatory companions. Confirm pairing, synthetic provenance, step budgets and strict final L08 binding. |
| [Finite grids](../order-minima/README.md) | GPT-6.2 Sol | `6ce100d`, clarification `62b40a6` | Accept six certified minima, degraded series and [independent Fourier residuals](../order-minima/residual.json). Enforce the arithmetic assumptions of the certificates in D1. |
| [Transient strips](../strip-accuracy/README.md) | GPT-6.2 Sol | `fcbe1b61` | Accept A05, A06, A10 and companions. Recomputed Stoker and Ritter cell averages, wave locations and the Manning decay. All five accuracy caps reject faults. |
| [Steady strips](../steady-strips/README.md) | GPT-6.2 Sol | `770d095b` | Accept A07 and A08. Recomputed 800 analytical averages within 3.9e-15 m. Pressure and stage perturbations reject all nine limits between them. |
| [Oscillations](../basins/README.md) | GPT-6.2 Astra | `3e7c4a13` | Accept A11, L02 and companions. Nine caps reject degraded trajectories. Both projections agree on the verdicts. A stationary offset disk defeats the planar radius metric alone. |
| [Steep bed](../steep-bed/README.md) | GPT-6.3 Astra | `3d1c5ca3` with the L03 and L04 packet (manifest `f2bb0f7a`), terminal correction in `fa1daf2` and discharge correction `227c8b2` | Accept L03 depth and the corrected L04 invariant. Recomputed 1,550 cell means within 8.00e-16 m, the twenty stationary errors within 8.02e-17 m² and the scalar contraction for eight ratios. |
| [Córdoba](../cordoba-score/README.md) | GPT-6.2 Astra | `84efad00` | Accept M01 stage only. Checked raw XML in eight experiments, 168 stations and exclusion of outlet forcing. The 0.0002 m scale is instrument calibration, not total uncertainty. |

## Conditions of use

[Recompute](audit.py) the [28 signed margins per solver](results.json) with
`python3 -B validation/reports/gates/r0/freeze/audit.py`. Values are the
limit minus the error in the case unit. Negative values remain failures.
Use the larger external sensitivity for A05, A06 and A10, the primary
projection for the basins and the default external reconstruction for L03.
Twelve external errors exceed the limits, including all five L03 grids.
Relaxing these limits would lose discrimination or break an earlier cap.
Keep [both grid descriptions](../../../../../docs/science/protocol.md#5-setting-thresholds)
and initial projection errors with each comparison.

- Require each paired selection in both directions. Record initialization
  and every accepted update, reject missing states, check positive finite
  denominators and confirm the arithmetic budget before issuing a verdict.
  The original allowances support at most 900 updates per axis on A05/A06,
  450 on A11 and 45,035 and 4,503 on planar and radial L02. The
  [random budgets](../random-invariants/README.md) assume the registered
  transfer and reduction arithmetic. A04 checks depth symmetry and A09
  final longitudinal velocity only. L08 binds the final A11 file bytes.
- Direct free ends give an A10 relative error of 1.9953 with the wrong sign.
  The extended strip qualifies only uniform continuation. Both end traces
  matched at 80 endpoints per axis including the recovered first step.
  The extended integration domain differs from the scored interior.
- On the steady strips the initial projected row depth L1 differences are
  0.00078125 m² for the subcritical and shocked bumps, 0.029091796875 m²
  for the transcritical bump and 0.0462811917528111 m² for A08.
  The maximum local A08 discharge difference is 0.220266344931497 m²/s
  near the jump. The revised initial inlet flux is 4.001448 m³/s against
  4 prescribed. Starting at rest reached inlet trace Fr 1.00230 at
  0.08443 s. The old transfer gave 5.550439 m³/s. Keep this failure.
  D1 must prove actual time integration and forcing over 600 s for the
  replacement steady maintenance test. A static copy could pass it.
- Treat the analytically tangent initial L02 square as zero wet area only
  where the geometry proves tangency. Keep the failed quadrature evidence.
  Verify complete trajectories in both basins.
- The L04 reviewer rejected the proposed terminal 1e-8 as a roundoff
  allowance. With no intermediate deadline, the sharpened contraction plus
  the 3,662-step allowance is at most 9.222e-12. Apply 1e-11 to both
  terminal and stepwise tests. This is a discrete uniform-flow invariant
  with a translated periodic bed. No external equivalent is claimed.

## Research exceptions

Keep L05 and L06 as preregistered drafts. L05 needs a matched shifted
periodic seam and a discriminating comparison at both amplitudes. L06
needs a momentum-only cutoff and a Ritter fault outside the nominal range.
Depth clipping changes the initial state. See the [sweeps](../steep-bed/README.md).
Keep M02 to M04 outside scoring pending measurement uncertainty and complete
records, survey alignment and independent forcing, or historical terrain
rights respectively. See [coverage](../measurement-coverage/README.md)
and [sources](../../../../../docs/data/sources.md). Do not use M01 to
claim a measured transient front, jump toe, arrival time or peak.
