# TELEMAC dam breaks at corpus grid spacing

TELEMAC-2D 9.1.2 ran Stoker (A05) and Ritter (A06) with the same physical strip, grid spacing, comparison time and analytical cell averages as the HydroFlow error-level cases. All four final-time errors fall within the historical candidate bounds. The two solvers use different computational meshes, and TELEMAC uses its own wetting and drying and Courant step calculation. This evidence supports the scale of the candidates. Strict same-mesh evidence and written acceptance are still pending. [Primary results](results.json), [TELEMAC qualification](../code-tiers/telemac/README.md), [historical candidates](../seuils/CHALLENGE-SEUILS-2.md).

| Case | Metric | HydroFlow research oracle | TELEMAC | Historical candidate |
| --- | --- | ---: | ---: | ---: |
| A05 | Depth L1 (m²) | 1.637e-4 | 2.109e-4 | 2.500e-4 |
| A05 | Discharge L1 (m³/s) | 2.622e-5 | 3.504e-5 | 4.000e-5 |
| A06 | Depth L1 (m²) | 1.863e-4 | 2.317e-4 | 2.800e-4 |
| A06 | Discharge L1 (m³/s) | 3.438e-5 | 4.000e-5 | 5.200e-5 |

The published oracle trial used longitudinal free outflow. A later replay with the corpus wall boundaries measured the same errors to roundoff at 6 s. The table uses the published oracle values. Both cases are still drafts. [Oracle outputs](../seuils/resultats/oracle-seuils-2.json), [boundary replay](../threshold-review/README.md).

The authors' Ritter HLLC control qualifies the installed solver on their dry-bed configuration. A06 transfers that solver to the shallower corpus strip, and A05 uses it with a wet downstream bed. The corpus comparisons use the analytical CSVs directly. [Third-party reference decision](../../../../../docs/architecture/adr/0011-code-tiers-oracle.md).

## Geometry and metric equivalence

- Both cases start from rest on a flat, frictionless 10 m × 0.1 m strip with closed walls, gravity 9.81 m/s² and the dam at 5 m. The left depth is 0.005 m. The right depth is 0.001 m for A05 and zero for A06. Both runs end at 6 s and use double precision and first-order HLLC with desired Courant number 0.9. [A05 setup](../../../../cases/a05-rupture-fond-mouille/case.toml), [A06 setup](../../../../cases/a06-rupture-fond-sec/case.toml).
- The 400 × 4 HydroFlow square footprints have sides of 0.025 m. The generated TELEMAC mesh divides each square along its southwest to northeast diagonal, giving 3,200 triangles and 2,005 nodes. A second run transposes geometry and boundary ordering with counterclockwise elements. The mapping retains the same physical comparison cells. TELEMAC advances on the triangular mesh and reports on vertices, while the research oracle advances Cartesian cell averages. The numerical CFL definitions and effective dry states can differ. The corpus dry-depth threshold of 1e-6 m has no asserted equivalent in the TELEMAC configuration.
- The restart field assigns each dam-face vertex the mean of the two states. Its continuous affine interpolant spreads the jump across the two adjacent squares and preserves total water volume. Compared with the corpus step, the initial projected L1 depth error per row is 5.0e-5 m² for A05 and 6.25e-5 m² for A06. The final errors include the effect of this initialization and the two discretizations.
- On each triangle, the replay integrates the affine depth and the product of the affine depth and longitudinal velocity. The latter is quadratic. It sums the two triangle integrals in each square, divides by the square's area and compares with the Stoker or Ritter CSV cell averages. For each axis and row it sums absolute errors times 0.025 m. The reported L1 is the largest of the eight row errors. A unit-square check with depth `x + 2y` and velocity `3x + 4y` confirmed the projected averages `3/2` and `37/6` for both mesh orientations. [Replay](replay.py).

## Additional observations

The transposition gap in projected depth is below 4e-18 m in both primary comparisons. This tests the mapping and the external solver's two oriented runs. The A06 minimum saved depth is zero in both axes. The primary output has six saved steps plus the initial state, so this minimum is sampled. A separate nominal-step sensitivity at 0.01 s retains the four historical bounds and saves 593 of 601 steps. It also has zero minimum sampled depth on A06. The corpus assertion about all steps still needs its own evidence. [Capped-step results](capped-step.json).

The trial covers the two dam-break configurations at 0.025 m spacing. Matching-grid comparisons remain open for other error-level cases. The complete L01 refinement series has separate theoretical and prototype evidence requirements.

## Offline replay

Run from the HydroFlow repository root. The command uses the qualified image by its exact local ID and runs with no network. The repository validation tree is mounted read-only. Each replay writes synthetic model inputs, solver logs, binary results and JSON into a new local scratch directory. The two archived JSON reports record the case, analytical reference, research oracle, replay script and solver input and result digests.

```sh
mkdir -p .work/equal-grid
out=$(mktemp -d "$PWD/.work/equal-grid/run-XXXXXX")
mkdir "$out/main" "$out/capped"
image=sha256:8ff78d2aebee4ca38c915ca340219b9cd374bff341b1b5638acd812d481efcd7
docker run --rm --pull=never --network none \
    --label project=hydroflow --label lot=R-B3 --user "$(id -u):$(id -g)" \
    --tmpfs /tmp:exec,size=4g -e OPENBLAS_NUM_THREADS=1 -e OMP_NUM_THREADS=1 \
    -v "$PWD/validation:/hydroflow/validation:ro" -v "$out:/results" "$image" \
    sh -ec '
        replay=/hydroflow/validation/reports/gates/r0/equal-grid/replay.py
        nice -n 15 python3 -B "$replay" /hydroflow /results/main "$1" a05 a06
        nice -n 15 python3 -B "$replay" /hydroflow /results/capped "$1" a05 a06 --nominal-time-step 0.01
    ' sh "$image"
sha256sum -c validation/reports/gates/r0/equal-grid/SHA256SUMS
```

The first setup attempt stopped before time integration because the steering file contained an unknown restart switch. The corrected configuration specifies the previous computation file and checks that the solver's time-zero output exactly matches the generated initial state. The replay verifies mesh connectivity, vertex coordinates, final time, field finiteness, solver scheme, wall classification and actual versus saved step counts before reporting the metrics.
