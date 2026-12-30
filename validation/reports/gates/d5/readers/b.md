HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would use it to prepare flood studies and compare how changes in conditions affect particular places. The project is in development, and its calculations are designed to run on the engineer’s own computer using published laws of physics. It calculates water speed and direction as averages over the full depth, and a real flood could arrive earlier or later than calculated. Its results are unsuitable for live warnings, safety decisions, or certifying compliance with legal requirements.

1. Engineers would use HydroFlow to study which places flood, how deep the water gets, and when it reaches specific locations.
2. The engineer supplies the ground heights and describes how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the first time the water-depth graph rises above zero.
4. Copy the study, change the incoming water in the copy, and keep the ground heights and other conditions the same. Compare the copy with the original.
5. The numerical results should come from calculations based on published laws of physics, run on the engineer’s own computer.
6. It requires repeating the calculation in finer detail around the narrow passage.
7. Programs would check that the water adds up and compare the results with cases whose answers are already known. Software agents would inspect the evidence and try the instructions. The physics calculation would supply the numbers.
8. Look for the data sources, assumptions, and limits associated with the result.
9. No. The project is intended for studies prepared in advance. Live warnings, safety decisions, and certification of legal compliance are outside its scope.
10. A reader can save a test study to see how runs are recorded, calculate depths for an imaginary lake at rest, inspect those calculated depths in Studio, and use fictional examples to explore the planned workflow.

Term introduced before its definition: “lake bed” first appears in the list of things to try and is defined later as the ground under the water.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
