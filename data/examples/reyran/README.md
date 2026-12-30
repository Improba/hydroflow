# Reyran gorge exercise

This fictional instantaneous release uses current terrain. It cannot reconstruct
the 1959 event, predict flooding or support safety decisions. The reservoir, bed,
roughness, bridge opening and boundary choices below are assumptions. No observed
water levels, discharges or travel times constrain the calculation.

## Prepare the inputs

From the repository root, use Python 3.11 or later and the built CLI. The offline
command below requires the six registered IGN tiles in `data/cache`. With an
empty cache, first run `scripts/fetch_data.sh --cache data/cache reyran-gorge` to download them.
See [sources and rights](../../../docs/data/sources.md) and the original
[data manifest](../../manifest.toml). The generator uses the standard
[terrain command](../../../docs/contracts/terrain.md) without network access.

```sh
python3 data/examples/reyran/prepare.py target/release/hydroflow data/cache .work/reyran
python3 data/examples/reyran/check_inputs.py .work/reyran
```

Choose a new output directory. The command writes six studies, validates and
estimates each through the CLI and checks the regenerated [manifest](manifest.json).
The second command checks the footprint by labelling connected cells separately,
compares variant differences and tests connectivity at and just below the
reported levels. Neither command starts a simulation. The manifest records study
digests, source attribution, reservoir inventory, probe positions and geometric
diagnostics. Retain the source licences and attribution with derived data.

## Compare the roughness assumptions

Use `baseline.json` and `rougher.json`. Their names and uniform Manning coefficients
differ. The lower value of 0.035 and higher value of 0.045 follow the
[site trials](../../../docs/data/sites.md). Neither value is calibrated.

- IGN LiDAR HD elevation means on a 400 by 600 grid at 5 m serve as the bed.
  Water surfaces can obscure the channel bed. The gorge covers 6 km² of the
  96 km² valley trial, omitting the lower valley and the coast. There is no
  coastal fill, prescribed sea level or tidal forcing.
- The fictional reservoir is at rest at 85 m NGF-IGN69. Starting at
  (1003830, 6275500) in Lambert-93, fill cells below that level with centres
  north of 6275350 m, traversing shared faces only. All other cells start dry.
  Release the full width immediately at time zero. The UTC date is arbitrary.
- Close the north edge and the northern 130 western faces. The remaining 470
  western faces and the entire south and east edges have free outflow.
  [Boundary preflight](../../../docs/science/gorge-boundaries.md) explains the
  split. Keep all terrain cells. Check backflow and approximate outflow warnings.
- Simulate 1,800 seconds with 22 workers, CFL 0.5, gravity 9.81 m/s² and dry
  depth 0.000001 m. Save depth and both velocity components every minute,
  including the initial state. Peaks sampled at this interval can miss extremes.
- Compare the Upper gorge and Lower gorge probes on either side of the A8. The
  [mask](../../../docs/contracts/exclusion-mask.md) excludes cells within an
  illustrative 100 m of the release, either crossing or the grid edges, using
  cell centres. This choice flags nearby structural and boundary uncertainty
  for inspection. It excludes the A8 probe from comparisons. Passing the mask
  check gives no assurance that other influences are negligible.

## Test each sensitivity separately

Compare each control with the baseline. Each uses the original initial depths
and zero discharges. Record the boundary balance and inspect downstream fields
before interpreting any peaks.

| Input | Change and purpose |
|---|---|
| `west-wall.json` | Close the entire west edge, blocking the outlet where the Reyran leaves the domain. |
| `west-open.json` | Open the entire west edge, exposing the reservoir to outflow. |
| `lowered-bed.json` | Sample each registered BD TOPAGE Reyran segment at intervals shorter than 2 m. Lower each sampled cell whose centre lies south of the release by 1 m once. This represents uncertainty along the axis only. |
| `a8-opening.json` | Narrow the existing low passage beneath the A8 in the assumed terrain. The dimensions below are illustrative. |

The [earlier A8 diagnostic](../../../validation/reports/gates/r0/reyran-a8.json)
locates two nearby road crossings. Orient a rectangle along the line joining them,
centred at its midpoint, 40 m long and 60 m across. Keep the central 10 m strip
(two nominal cell widths) unchanged. Raise lower shoulders within the rectangle
to 37 m NGF, a rounded approximation of nearby high ground. This represents
partial obstruction. Deck elevation, piers, clearance and pressurised flow
remain unresolved.

Use the two earlier upstream and downstream seed pairs. In a square extending
150 m each way from each crossing, find the lowest elevation at which a path
links the seeds across cell faces. Separately count cells below 34 m NGF in the
rectangle, near the earlier connection level. A path can remain connected even
when less area is available for flow. These terrain checks alone establish
neither conveyance nor the actual opening.

## Measure the sensitivity runs

With the six checked inputs, use the same release CLI and matching worker.
This separate command uses GNU time on Linux. It writes one archive per
study and preserves the logs. Start with a new destination.

```sh
nice -n 10 python3 -B data/examples/reyran/sensitivity.py target/release/hydroflow .work/reyran .work/control-runs
```

See the [measured controls](../../../validation/reports/gates/d2/examples/sensitivity.md).
Read `sensitivity.json` together with the per-run logs and manifests.
Each admissible probe uses all 31 saved times. Its peak time is the first
saved occurrence. The largest absolute depth change compares matching
times. Peak surface elevation also accounts for changes in bed elevation.
The footprint counts cells dry initially and wet at least once on a saved
frame. It includes the full grid and serves only as a numerical diagnostic.

**The fully open west control exhausted the 100,000-step budget.** Free
outflow exposed the initial reservoir and admitted unrealistic inflow.
The script records this specific non-convergence, finishes the independent
controls, writes its report and exits unsuccessfully. It leaves no probe
series or inundation footprint for the incomplete control. Do not compare
its stopping volume with final volumes at 1,800 s. Other unexpected failures
stop the script immediately. A small balance residual can coexist with
unphysical boundary exchange.
