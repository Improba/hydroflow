HydroFlow is a project in development for engineers preparing flood studies. It aims to show where floodwater goes, how deep it gets and when it arrives. Engineers would supply ground heights and water flows over time, then compare calculations under different conditions. The calculations would use published laws of physics and run on the engineer’s own computer, including offline. HydroFlow is intended for studies prepared in advance and cannot be used for live warnings, safety decisions or regulatory approval.

1. Engineers preparing flood studies would use it to study where the water spreads, how deep it gets and when it reaches places such as roads, schools and bridges.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the first time the depth graph rises above zero.
4. Copy the study, change the incoming water in the copy and leave the ground heights and all other settings the same. Keep the original study for comparison.
5. The numerical results should come from calculations based on published laws of physics. The calculation should run on the engineer’s own computer.
6. Repeat the calculation in finer detail around the narrow passage, using smaller patches of ground.
7. Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions. The physics calculation supplies the numbers.
8. Look for the data sources, assumptions and limits alongside the result.
9. No. HydroFlow is for studies prepared in advance. Its results cannot be used to issue live warnings, make safety decisions or certify that a project meets legal requirements.
10. Run a small Linux example with invented numbers to see how a study is saved. Compare calculations on an invented lake to check whether the water surface stays level over an uneven bed. Open a saved result in Studio to see how depth changes over time at a selected spot. Open the fictional browser screens to explore the steps in a planned study.

Unfamiliar terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
