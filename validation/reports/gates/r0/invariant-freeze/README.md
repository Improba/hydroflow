# Exact-invariant candidates for the R0 freeze

The [candidate audit](caps.json) records 29 first-order maxima across 13
non-negotiable cases. Codex (GPT-6) prepared the candidate definitions and
checked them against the archived controls on 29 December 2026. Written
independent ratification and promotion belong to the collective pre-engine
freeze under the [validation protocol](../../../../../docs/science/protocol.md).
The [audit script](review_caps.py) checks the caps and linked local reference
digests. The evidence consists of research-oracle trajectories and synthetic
controls.

## Parameter provenance and scope

The initial tests and their boundary conditions are the ones registered before
this review. HydroFlow selected the computational grids, evaluation schedules,
CFL and dry depth convention. The latter two settings follow the
[2D model](../../../../../docs/science/models/shallow-water-2d.md).
The numerical constructions below test specific discrete properties.

| ID | Parameter origin and scope | Evidence |
|---|---|---|
| A01 | Project-defined 64 m square, 1 m cells, sinusoidal bed with a 0.3 m step, and 2 m still stage. The analytic surface and zero momentum provide a submerged well-balancing control. | [Lake controls](../corpus-review/README.md#candidate-decisions) |
| A02 | Project-defined cone and rectangular block on the A01 bed produce exposed cells amid an initially wet perimeter. The fixed dry mask measures stored depths, including leakage below the dry cutoff. | [Shoreline control](../corpus-review/README.md#a02-missing-dry-area-check) |
| A03 | Project-defined circular release from a 4 m stage on the A02 bed, with walls and Manning coefficient 0.03. A closed domain fixes total volume. The balanced negative-depth fault independently challenges positivity. | [Mass and depth controls](../corpus-review/controls.json) |
| A04 | Project-defined disk in a flat 20 m square. The exact centered index test, binary-exact 2 m and 0.5 m depths and walls preserve the initial reflection and transposition symmetries. The observables use depth alone at all steps. | [Off-axis perturbation](../corpus-review/controls.json) |
| A05 and A06 | Stoker and Ritter supply the 10 m domain, 5 m dam, 5 mm left depth, right depths of 1 mm and zero, and 6 s evaluation time. HydroFlow embeds them in both orientations of a four-row Cartesian strip, with walls on every side. | [SWASHES parameters](../../../../../docs/science/bibliography.md#29-validation-cases), [shift and negative-depth faults](../threshold-review/README.md), [fixed-step A06 observations](../step-coverage/README.md) |
| A09 | HydroFlow selects the 100 m strip, slope 0.001, Manning coefficient 0.03 and unit-width discharge of 1 m²/s for the derived Manning solution. The 100-step check measures final longitudinal velocity with the prescribed discharge and stage and the open-face slope correction. | [Derivation](../../../../../docs/science/bibliography.md#projet2026solutions), [open-face switch](../corpus-review/controls.json) |
| A10 | HydroFlow selects the 10 m flat strip, depth of 0.05 m, unit-width discharge of 0.05 m²/s, Manning coefficient 0.03 and final time of 10 s for a decay problem derived from the Manning law. Free outflow copies the spatially uniform state at both open ends. The sign reduction retains the last nonzero sign across zeros. | [Derivation](../../../../../docs/science/bibliography.md#projet2026solutions), [reversed friction control](../mixed-invariants/README.md) |
| A11 and L02 | SWASHES v7 §4.2.2 supplies the parabolic basin solutions. The analytic modules record their parameter values and the radial radius interpretation. HydroFlow registers the one-period 100 by 100 planar grid and the ten-period 200 by 200 grids with wall boundaries. | [SWASHES citation](../../../../../docs/science/bibliography.md#delestre2013swashes), [ten-period references and controls](../ten-periods/README.md) |
| L07 | Project-defined seed, integer generator, ticks and anchors produce 200 traversable synthetic arrays with wet cells, dry cells, bed steps, both velocity signs and variable friction. Each draw uses its own strictly positive initial volume. | [Generator](../reproducibility/README.md#l07-deterministic-random-beds), [roundoff and replay](../random-invariants/README.md) |
| L08 | Project-defined worker counts 1, 2 and 8 reuse the entire A11 setup and compare final stored binary64 state bytes. | [Comparator specification](../reproducibility/README.md#l08-canonical-final-state-bytes), [draft replay](binding-draft.json) |
| L09 | Project-defined dyadic depth and flow, face-aligned footprint and deliberately high roof permit an exact non-overtopping mass budget and an independently calculated first-step response. | [Geometry and five controls](../isolated-building/README.md) |

## Paired exact controls

The five companions preserve the [migration preview's](../mixed-invariants/README.md)
case identities and setups. Verify that each pair uses identical settings,
initial fields and completed trajectories. Select the companion at the
pair's declared profile and carry its verdict into the mandatory gate checks.
Use the paired accuracy case for discrepancies against analytical profiles.
Reject omitted or nonfinite observations in D1 before evaluating metric
reductions. All-step metrics cover initialization and every accepted update.
For A05 and A06 the transposition gaps compare corresponding stored depths
at the registered final time. For A11 the volume budget retains the archived
385-step scale.

### L02 volume

The fixed relative caps are **1e-10 planar** and **1e-11 radial**.
The archived SRM replay runs 7,504 and 2,538 accepted updates, respectively.
The ten-epsilon allowance per update rounds upward to those caps, with
relative scale one. Using binary64 epsilon, each cap can cover at most
45,035 and 4,503 accepted updates, respectively. Record the observed update
count and fail the evidence applicability check if a trajectory exceeds
its limit. Keep the caps fixed. Check that the implementation uses shared
interior mass flux and exactly zero mass flux at the walls.

Accurately sum all stored depths and multiply by the cell area at every
accepted update. Normalize by the finite, positive initial volume of the
same run. The archived replay stops at every tenth of a period for the
paired accuracy metrics. The short output-only negative control returns
zero for transient loss in each basin. Its all-step version crosses each
cap. For planar initialization, the registered quadrature has a small
negative residue at a rationally verified zero-area tangent cell. Zero the
three conserved components there in the common initializer and preserve
the raw reference artifacts. The [ten-period report](../ten-periods/README.md#reference-and-sampling)
gives the cell coordinates and proof.

## Reproduction and final L08 binding

Run the candidate audit from repository root with Python 3.11 or later.
The second command compares the original draft at `7e2759b` only.
The later A11 evidence, verification and status each change its digest.
Use the strict replay below after promotion.

```sh
p=validation/reports/gates/r0/invariant-freeze
python3 -B "$p/review_caps.py" | diff -u "$p/caps.json" -
python3 -B "$p/replay_binding.py" --draft | diff -u "$p/binding-draft.json" -
```

For final promotion, finish the handwritten status and verification changes
to A11 and L08 first. Refresh L08 against those final A11 bytes, then
regenerate the lock and matrix. Save the strict replay output with the
final freeze evidence.

```sh
p=validation/reports/gates/r0/invariant-freeze
python3 -B "$p/replay_binding.py" --refresh
cargo run --offline --locked --manifest-path xtask/Cargo.toml -- lock
cargo run --offline --locked --manifest-path xtask/Cargo.toml -- matrix
python3 -B "$p/replay_binding.py"
```

The strict mode requires ready A11 and L08 definitions and verifies both
case digests against the generated lock. If A11 is deferred, the existing
L08 contract depends on a separate ratified change before promotion.
The [binding replay](replay_binding.py) also checks the initializer and
A11 reference digests, then reruns the synthetic comparator controls
for buffer length, final time, worker counts, nonfinite values, and
byte differences including signed zero. D1 supplies the real worker
metadata and final state buffers.
