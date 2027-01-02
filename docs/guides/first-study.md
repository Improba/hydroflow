# A first study, from the file to the results

This guide runs an invented flood twice, with more then less water, and compares the two.
The valley, the river and the flood are fictional. Allow ten minutes once the
[programs are built](../../README.md#try-it). You also need Python 3.

Both runs use the [staggered calculation](../science/models/staggered.md), the one to choose
for every new study. It is experimental: read its [limits](../science/models/staggered.md#6-limits)
before you use it on a real place.

## 1. Write the two studies

A study is one JSON file. The [bridge example](../../data/examples/bridge/study.json) has no
`scheme`, so it would run with the earlier calculation. Run this from the top folder of the
project to write two copies that choose the new one and record the maximum maps.

```sh
mkdir -p .work/first-study
python3 - <<'PY'
import json
from pathlib import Path

examples = Path("data/examples/bridge")
for name, flow in [("more", "original-inflow.json"), ("less", "reduced-inflow.json")]:
    study = json.loads((examples / "study.json").read_text())
    study["name"] = f"Fictional bridge, {name} water"
    study["numerics"]["scheme"] = {"kind": "staggered"}
    study["outputs"]["hazard"] = {"depth_thresholds_m": [0.05, 0.5]}
    for side in study["conditions"]["boundaries"]:
        if side["edge"] == "west":
            side["condition"]["value"]["discharge"]["inflow_m2_s"] = json.loads((examples / flow).read_text())
    Path(f".work/first-study/{name}.json").write_text(json.dumps(study))
PY
```

## 2. Check, then run

```sh
cli=target/ci/hydroflow
runs=.work/first-study/runs
"$cli" estimate .work/first-study/more.json
"$cli" --root "$runs" run .work/first-study/more.json > .work/first-study/more.out 2> .work/first-study/more.log
"$cli" --root "$runs" run .work/first-study/less.json > .work/first-study/less.out 2> .work/first-study/less.log
more=$(sed -n 's/^run_id=//p' .work/first-study/more.log)
less=$(sed -n 's/^run_id=//p' .work/first-study/less.log)
cat .work/first-study/more.log
```

Read the warnings. Here one says that water enters beside water that leaves on the east
side, so speeds near that side are doubtful.

## 3. Read and compare

```sh
"$cli" --root "$runs" at "$more" Bridge
"$cli" --root "$runs" at "$less" Bridge
"$cli" --root "$runs" compare "$more" "$less"
"$cli" --root "$runs" export hazard "$more" .work/first-study/maps
```

`at` gives the greatest depth at the place named Bridge, when it happened, and how long the
water stayed above each depth in `depth_thresholds_m`. `export hazard` writes the same
values as [maps](../contracts/hazard.md) that QGIS can open. Only the place of the bridge is
marked: its deck and piers are not calculated.

`compare` also covers speeds. Its largest speed differences here come from films of water less
than a millimetre deep, where speed means little. Read speed together with depth.

## 4. Look at it in the Studio

Build the pages as in the [Studio setup](../contracts/studio.md#local-studio-service), then
start the server on these runs and open the address that it prints.

```sh
target/ci/hydroflow-server --root .work/first-study/runs --port 0 --studio-dir front/dist
```

Open **Run history** and choose the run with more water. Select **Point · Bridge** under
**Observation** and move the timeline.

![Map of water depth in an invented valley, with the river spreading over both banks.](images/bridge-depth.png)

*Depth after 168 seconds. Readings are excluded in the hatched cells.*

![Curves of depth and speed at the place named Bridge over six minutes.](images/bridge-curve.png)

*Depth and speed at the same place. Every value comes from this fictional run.*

The maps of peaks in the Studio read the saved times only. The arrival and duration maps are not in it yet.

## 5. Use your own place

In the Studio, choose **New study** and answer its five questions. You need an
[elevation file](../contracts/terrain.md) in French Lambert-93 with NGF-IGN69 heights, the discharge of
the river and the friction of the ground. Click the map to show where water comes in, where it leaves and
the places to follow. **Run** lists what is missing. After the run, each place has its highest depth,
when it happened and how long the water stayed above the depth you chose.

For anything else, write the study file:

- Start from the [channel example](../../crates/hydroflow-model/examples/channel.json). Read
  [how a study is laid out](../contracts/resume.md#organize-the-input) first: its rows go from north
  to south. The pages linked below also describe a checking format whose rows go the other way.
- Give the [rivers and levels at the edges](../contracts/hydraulic-study.md#boundary-conditions), then the
  [friction of the ground](../contracts/hydraulic-study.md#manning-roughness) with its source.
- Declare each dyke, weir, gate or bridge as a [structure](../contracts/hydraulic-study.md#structures),
  or ask for smaller cells with [fine zones](../contracts/fine-zones.md). One study cannot have both.
- Run again with smaller cells before you rely on a maximum. Agreement between two sizes is
  [not enough](../science/limits.md) where a steep wave meets a wall or slow water.

Next, see the [command line guide](cli.md), the [Studio guide](run-list.md) or how to
[run a series of studies](campaigns.md).
