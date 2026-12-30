HydroFlow is a project in development that aims to help engineers study where floodwater spreads, how deep it gets, and when it arrives. Engineers would use it to prepare studies in advance and compare how changing one input affects the results. The calculations use published laws of physics and run on the engineer’s own computer, including offline. HydroFlow averages water speed and direction over the full depth, so it cannot show how they differ between the surface and the bottom. Its results must not be used for live warnings, safety decisions, or certification that a project meets legal requirements.

1. Engineers would use HydroFlow to study which places flood, how deep the water gets there, and when it reaches them.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the first time the water depth graph rises above zero.
4. Keep the original study and change only one input in a copy, such as the amount of water entering the area. Keep all other inputs the same.
5. The numerical results should come from calculations based on published laws of physics. The calculation should run on the engineer’s own computer.
6. Recalculate the flow around the passage in finer detail. The engineer would choose how precise the result needs to be and approve where to add detail.
7. Automated checks would verify that the water entering, leaving, and remaining in the area adds up and compare results with cases whose answers are known. Software agents, programs that follow instructions to perform tasks, would inspect the evidence and try the instructions. The physics calculation supplies the numbers.
8. Look for the data sources, assumptions, limits, and any warnings.
9. No. HydroFlow is for studies prepared in advance. Its results cannot be used to issue live warnings, make safety decisions, or certify legal compliance.
10. You can compare two fictional floods in Studio and see how changing one input affects the calculated depth at the bridge location. You can also save a test study to check how files are stored, calculate and inspect an imaginary lake to see whether its surface stays level over uneven ground, and preview the planned screens with made-up values.

**Term used before its definition in the README**

- **Lake bed** means the ground under the water.

**Installation check commands**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
