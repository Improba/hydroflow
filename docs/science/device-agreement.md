# Agreement with the CPU reference

Freeze this [comparison matrix](../../validation/cases/l08-identite-fils/device-agreement.toml)
before the first accelerator trial. It accompanies the L08 reproducibility
case. The L08 bitwise rule for CPU thread counts and the D1 acceptance
limits remain unchanged. The new comparison is an independent additional
requirement outside the D1 physical validation count.

## Selected requests

Apply the same limits to every candidate precision. Run the entire
selected profile. The extended profile includes the compact one.
A partial comparison or an unavailable target cannot pass a profile.
Use the registered grid, bed, boundaries, time control, friction, dry
threshold and initial conditions unchanged except for the explicit
high-datum fixture below.

| Profile | Input | Recorded states to compare |
|---|---|---|
| standard | A02 island lake with variable bed | Initial and all 200 steps |
| standard | A03 collapse with friction, wetting and volume check | Initial and all 500 steps |
| standard | A09 normal flow with discharge and stage boundaries, x and y | Initial and all 100 steps |
| standard | R02 dry-bed release, x and y | Initial and 6 s |
| etendu | L01 Stoker and Ritter, 3,200 by 4 and transpose | Initial and 6 s |
| etendu | L02 planar and radial, ten periods each | All 101 original ticks, carrying each endpoint into the next interval |
| etendu | High-datum lake | Initial and all 200 steps |
| etendu | Bridge and reduced inflow | Every 6 s from 0 to 360 s |
| etendu | Gorge and higher friction | Every 60 s from 0 to 1,800 s |

For the high lake use A02 with z′ = 500 + 0.01(z − 2) m, depth
max(0, 500 − z′) m and zero discharge. Construct the input in binary64.
This stresses subtraction at a large datum. Use the actual water depth
for normalization. The reference issue and numerical design anchors
come from the [R0 GPU controls](../../validation/reports/gates/r0/gpu.json).

Require matching step indices on step-count requests. Limit absolute
clock drift at each step to 1e-5 times CPU elapsed time at that step.
This uses the same relative budget as volume so that clock drift cannot
dominate the integrated flux error in steady flow. Require exact physical
sample times elsewhere. Report internal step counts separately. Never add
an output stop to match adaptive time steps, as explained in
[limitation S-14](limits.md). For interval chains, each candidate must
propagate its own state throughout.

## Norms and budgets

Retain every cell including dry films and cells excluded from field
readings. Match grid geometry and orientation. Use south-first rows
and positive east and north discharges. For application archives convert
the saved velocity components to unit discharges by multiplying by the
saved depth in binary64. Require zero velocity at inactive cells.
Take H from the maximum initial CPU depth and Q = H√(gH) from that
input, following the [R02 scale convention](../../validation/cases/r02-dry-bed-dam-break/case.toml).
For h, qx and qy the respective scales are H in metres and Q, Q in m²/s.

At every saved state, for **each** component require

- arithmetic mean of absolute differences ≤ 1e-5 times its scale,
- largest absolute difference ≤ 1e-4 times its scale,
- largest absolute depth difference also ≤ 0.001 m.

Use the R0 relative volume budget as an engineering target for the
domain mean. Allow ten times that budget locally to admit isolated
rounding differences while limiting concentrated errors. As a check on
the size, in R02 the mean budget corresponds to 5e-7 m² over the 10 m
strip averaged across its four rows. Even if concentrated in one row,
2e-6 m² is below one percent of the [A06](../../validation/cases/a06-rupture-fond-sec/case.toml)
depth-error ceiling. These are prospective numerical agreement budgets.
They cannot certify errors against nature.

Reject nonfinite data, negative depths or nonzero discharge at or below
the dry cutoff. Count every wet/dry disagreement. In moving flows allow
a disagreement only when neither depth exceeds twice the cutoff, limiting
ambiguity to one additional cutoff of water. For both lake cases preserve
the initial mask exactly and require wet depth drift at most 1 mm and
speed at most 0.01 m/s. These are absolute R0 guardrails.

Compare independently summed volumes at every saved state within 1e-5
of the larger of initial and current CPU volumes. For closed cases also
bound drift from initial volume at every sample. For open boundaries
check the final [balance residual](../contracts/diagnostics.md#reading-the-volume-balance)
relative to the largest volume term. Compare gross inflow, outflow and
backflow separately within 1e-5 of the CPU balance scale. Preserve both
warning types and limit first-occurrence shifts to 1e-5 of total duration.
No cancellation between components, frames or cases is allowed.

## Controls before a device run

Require an exact CPU replay and a nonzero within-limit perturbation to
pass. Require numerical failure on a volume-neutral two-cell depth error,
a broad bias below the pointwise limit and a reversed discharge. Refuse
a shifted or missing sample, a wrong reference digest and an inactive
cell carrying momentum. Retain the failed controls. Bind input and
reference digests before device evaluation and report target, precision
and failures explicitly. Keep the [D1 exceptions](../plans/archive/d1.md#13-closeout)
and [capacity limits](../../validation/reports/gates/d5/cpu-capacity.md)
separate. No agreement result replaces physical validation or licenses
a larger study.
