HydroFlow is being developed to help engineers study where floodwater goes, how deep it gets and when it arrives. Engineers would use it to prepare studies in advance and compare how flooding changes under different conditions. The calculations would use published laws of physics and run on the engineer’s own computer without an internet connection. The model describes water speed and direction averaged over the full depth, and a real flood could arrive earlier or later than calculated. HydroFlow is unsuitable for live warnings, safety decisions or certifying compliance with legal requirements.

1. Engineers would use HydroFlow to study which places flood, how deep the water gets and when it reaches places such as roads, schools and bridges.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the first time the depth graph rises above zero.
4. Copy the study and change the incoming water in the copy. Keep the ground heights and all other conditions the same, and retain the original study for comparison.
5. The numerical results should come from calculations based on published laws of physics. The calculation should run on the engineer’s own computer.
6. Repeat the calculation in finer detail around the narrow passage after calculating the whole valley. Enlarging the map only enlarges the existing picture.
7. Programs would check that the water adds up and compare the results with cases whose answers are already known. Software agents, programs that follow instructions to perform tasks, would inspect the evidence and try the instructions. The physics calculation alone would supply the numbers.
8. Look for the data sources, assumptions and limits reported with the result.
9. No. The README rules out live warnings, safety decisions and certification that a project meets legal requirements.
10. A reader can save a test study with made-up numbers to see how runs are stored, calculate the depths of an imaginary lake at rest, inspect those saved depths in Studio, a browser application that runs locally, and explore drawings with fictional data to see how a future flood study could work.

**Unfamiliar terms introduced before their definition:** none.

**Commands from Try it**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
