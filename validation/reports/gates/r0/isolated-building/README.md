# Isolated building control

[L09](../../../../cases/l09-batiment-isole/case.toml) fills the isolated-building
design slot in the local R-B2 suite. It tests a single elevated footprint in
moving shallow water. A02 exercises a rest equilibrium around emergent terrain.
M02 uses measured flows in an urban district. The case remains a draft pending
independent written review.

## Representation and scope

The [D1 plan](../../../../../docs/plans/d1.md#d1-2-kernel-rules-state-fluxes-and-time-stepping)
specifies a uniform Cartesian grid with piecewise constant bed elevations.
The 2D
[model](../../../../../docs/science/models/shallow-water-2d.md#52-surface-reconstruction)
contains an emergent-step branch. Its dry-side mass and momentum fluxes are
exactly zero, and it gives the adjacent wet cell its hydrostatic wall pressure
contribution. The case uses this documented branch with dry raster cells
at the roof elevation included in the update. The domain walls are the only
prescribed boundary conditions.

D1 does not specify interior solid-cell masks, immersed boundaries or cut cells.
Passing L09 therefore supplies evidence for the grid-aligned, non-overtopping
raised-bed representation. Actual building forces, wake structure, flow
separation, overtopping, oblique footprints and internal wall geometry remain
outside the evidence. The 2D model treats flow near buildings as qualitative.
Applying D1 to a solid mask would require a separately specified representation
and wall-face controls.

The setup is a synthetic numerical construction with no external data, measured
parameters or imported solver outputs. Unit cell spacing and a face-aligned
rectangular footprint give exact cell areas and a simple volume budget. The
depth and velocity are binary fractions and start a nonzero transport toward
the building. The artificial roof height is chosen so that the mass budget alone
rules out overtopping. Friction is omitted to isolate the topographic step.
Gravity, CFL and the dry-depth convention follow ADR 0010 and the model sheet.

## Exact budgets and first update

The basin has 192 cells of area 1 m². Its eight roof cells are initially
empty and the other 184 cells each hold 0.25 m³. Initial volume is exactly
46 m³. A conservative update with a single mass flux per shared face and
zero flux on the external walls preserves that volume. If depth is
nonnegative, the deepest possible floor cell contains the entire volume,
equivalent to 46 m of water. Its surface is still at least 18 m below the roof.
With the candidate volume-drift allowance the lower bound is 18 m minus 4.6 × 10⁻¹² m. The argument
applies every step, without assuming the fluid stays uniformly distributed.

At each roof edge, the wet cell stage is below the dry roof at the start of
the update. The emergent-step branch sets zero mass flux and zero
dry-side momentum flux. Dry-dry faces have zero flux. Induction therefore
keeps the fixed footprint at zero depth and discharge. Evaluate raw
depth and both stored discharges over that fixed footprint at all 41
snapshots, from initialization through step 40. An active-wet mask would
miss leakage below the dry cutoff. Volume includes the footprint and every
other cell and uses accurate summation.

The initial normal unit-width flux between unobstructed floor cells is
(h_0 u_0) in the x direction and zero in the y direction. The roof
blocks the facing flux. Each west flank cell consequently gains
(Delta t_0 h_0 u_0 / Delta x) of depth and each east flank cell loses
the same depth. These cells share an x face with the roof with y indices
4 through 7 in zero-based indexing. Initially no flank cell shares a
domain wall. With equal cell widths, the CFL rule gives
(Delta t_0 = C Delta x / (u_0 + 2 sqrt{g h_0})). The first-step
comparison uses those eight depths, with the time step derived from the
prescribed setup. Freezing the initial state would satisfy the volume and roof
checks but fails this local response.

The zero caps apply to algebraically zero flux or the negative part of
a nonnegative state. For relative volume, the candidate allowance uses the
corpus convention of ten binary64 epsilons per step, rounded upward to a
power of ten. For the first update the proposed scale is one meter and
the allowance is 32 epsilons rounded upward, covering a calculation with
one square root, a CFL evaluation, one flat-face mass flux and one depth update.
Both roundoff multipliers are candidate allowances. Review must confirm
the chosen arithmetic and all-step output interface before freezing them.

## Executable evidence

The [checker](verify.py) derives geometry and volume with rational arithmetic,
evaluates the first-step reference with decimal guard digits, and compares it
with a binary64 ledger using the initial flux on each flat wet face. It imports
no engine or research solver code. It reduces metrics on the ledger's initial
and first-update states, repeats the first-update state for later metric
fixtures, and injects one fault at a time. The repeated snapshots test the
observables only. They are not a computed hydraulic trajectory.

The [generated record](controls.json) binds the case digest and records the
budget, expected first-step depths and threshold candidates. Each of five
faults trips its intended metric. The balanced negative cell and paired
sub-cutoff roof leak leave the total-volume metric passing. The missing
flank response leaves the volume, depth positivity and roof metrics passing.
The clean fixture meets every candidate cap.

From the repository root with Python 3.11 or later:

```sh
python3 -B validation/reports/gates/r0/isolated-building/verify.py | diff -u validation/reports/gates/r0/isolated-building/controls.json -
```

Preparation and reproducibility check by Codex (GPT-6), 29 December 2026,
using the documented D1 scheme and synthetic calculations. A second-provider
review was not performed. Independent approval, threshold freeze and actual
engine validation remain pending.
