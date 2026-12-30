HydroFlow is a project in development that aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would use it to prepare studies in advance and compare how a change in conditions affects flooding. The calculations run on the engineer’s own computer and can run without an internet connection. The current water calculation describes speed and direction averaged over the full depth, so it cannot show how the water moves differently near the bottom and the surface. Its results are unsuitable for live warnings, safety decisions, or certifying that a project meets legal requirements.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets at places such as roads or schools, and when it reaches specific locations.
2. The engineer supplies the ground heights and describes how much water enters and leaves the study area over time.
3. At the initially dry bridge site, read the first time the water-depth graph rises above zero.
4. Copy the study, change one input, such as the amount of water entering the area, and keep all other inputs the same. Keep the original study for comparison.
5. The numerical results should come from calculations based on published laws of physics, run on the engineer’s own computer.
6. Recalculate how the water moves using smaller patches of ground around the narrow passage after calculating the wider area. The engineer would choose how precise the result should be and approve where to add detail.
7. Programs would check that the water adds up and compare calculated results with cases whose answers are already known. Software agents, programs that follow instructions to perform tasks, would inspect the evidence and try the instructions. The physics calculation supplies the numbers.
8. Check the result’s data sources, assumptions, limits, and any warnings shown with the run.
9. No. HydroFlow is for studies prepared in advance. Do not use it to issue live warnings, make safety decisions, or certify that a project meets legal requirements.
10. In Studio, the interface that opens in a browser, readers can run the fictional bridge study, read the highest saved depth at the bridge location, and compare two runs after changing one input. They can also calculate a lake at rest on an invented landscape and inspect saved depths, try saving a study with made-up values to check that file storage works, or preview drawings of the planned screens.

**Unfamiliar words or terms introduced before their definition:** none

**Installation check commands**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
