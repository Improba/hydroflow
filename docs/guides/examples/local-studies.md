# Three local studies

Open the [Studio](../run-list.md) on your computer. An input check verifies
that HydroFlow can run the study. It cannot tell you whether the assumptions
describe a real flood. These exercises use the research version of the
[depth-averaged model](../../science/models/shallow-water-2d.md).
The Relief view changes the camera. It uses exactly the same saved water
depths as Plan. The simulation computes one depth and one depth-averaged
horizontal velocity per cell. Tilting the view cannot reveal vertical
currents. The [research on adaptable accuracy](../../science/precision-adaptable.md)
explains how a future model could represent more vertical detail.

## A bridge in an invented channel

Choose **Fictional bridge flood**. The opened study is called **Fictional
bridge tutorial**. The [study](../../../data/examples/bridge/study.json)
and both incoming flows are bundled locally. No terrain service is needed.
It uses the earlier first-order calculation. The [first study guide](../first-study.md) runs it with the new one.
The Bridge probe marks a location. This experiment does not model a bridge
structure or estimate its capacity.

Inspect the incoming discharge per unit width on the west side. It starts
at 0.15 m²/s. The [original](../../../data/examples/bridge/original-inflow.json)
reaches 0.9 m²/s and the [alternative](../../../data/examples/bridge/reduced-inflow.json)
reaches 0.5 m²/s at the same time. The model interpolates linearly
between samples. Every six seconds, it saves a map.

## An overtopped dyke with a sluice

The [study](../../../data/examples/dyke/study.json) fills an invented reservoir until water passes over a dyke.
The dyke is absent from the terrain. Three [structures](../../contracts/hydraulic-study.md#structures) hold it: two crests and,
between them, a sluice with a gate below and a crest above. Run it from the command line.

```sh
target/ci/hydroflow --root .work/runs run data/examples/dyke/study.json
```

The [diagnostics](../../contracts/diagnostics.md#water-through-structures) in the manifest give the discharge, volume and peak of each opening.
At the end they add up to the 14.4 m³/s that enter.

## A fictional release on today's Reyran terrain

Follow the [input preparation and sensitivity checks](../../../data/examples/reyran/README.md)
before opening **Open prepared Reyran study** and selecting `baseline.json`.
That button checks the exact file against the registered examples.
Use **Open study file** for a modified study. Six IGN tiles are required
once, after which preparation works offline. Keep the IGN attribution and
Open Licence 2.0 information with the inputs.

The 5 m grid covers the gorge only, 6 of the original 96 km². Neither
the lower valley nor the coast is visible. The 85 m reservoir and sudden
release are invented. The surface seen by LiDAR stands in for the riverbed.
A one-minute sampling interval can miss the largest depth. Treat this
as a timing and sensitivity exercise. The initial benchmark missed the
one-minute execution target. Allow several minutes for the pair.
Check the [measured journeys](../../../validation/reports/gates/d2/examples/README.md)
before budgeting time.

**Depth and water level answer different questions.** Depth measures the
water column above the assumed bed. Add the bed elevation to obtain the
water surface elevation relative to the same vertical datum. In the
[bed sensitivity test](../../../validation/reports/gates/d2/examples/sensitivity.md),
lowering the bed by 1 m increased peak depth at Lower gorge by 1.018 m.
The peak surface elevation rose by only 0.018 m. The fully open western
boundary trial did not converge. Exclude it from the comparison.

## Run and compare

1. Open **Prepare study**, then **Check & run**. Select **Validate and
   estimate**. Review the boundaries, resource estimates, storage and
   assumptions. Choose **Start local run**. Keep the run identifier.
2. Open the results. Look at depth, speed and wet extent at the same saved
   time. Use the legend and units. A peak map combines different times.
   Its maximum at a cell can differ from the depth on the selected frame.
3. Inspect the warnings and the quality report. Free outflow can allow
   water to return across an edge. A small volume residual checks the
   accounting, even if the boundary admits unrealistic inflow.
4. Choose **Copy as variant**, enter a distinct name and choose **Reduced
   incoming flow** for the bridge or **Manning roughness 0.045** for the
   gorge. Select **Create variant**, then check and run that copy.
5. In **Compare run**, choose the original as A and the copy as B. Select
   **Compare runs**. Check the input differences before reading B minus A.
   A negative change in peak depth means the copy's largest saved value
   was smaller. The two peaks can occur at different times.
6. Read **Bridge** for the synthetic exercise. For the gorge, inspect
   **Upper gorge** and **Lower gorge**. The A8 crossing is excluded.
   An excluded point supplies no valid comparison. Treat any remaining
   point as conditional on the terrain, bridge and boundary choices.

Keep the run folders. Each contains the resolved study, its manifest and
the fields. The [command line guide](../cli.md) explains how to work with
the same local runs. The [software report](../../../validation/reports/logiciel.md)
records the independent replays and resource measurements.
