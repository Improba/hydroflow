HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. Engineers would prepare studies of places such as river valleys and villages, then compare different flood conditions. The project is in development and aims to calculate water movement on the user's own computer using published laws of physics. Its model averages water speed and direction over the full depth, so it cannot distinguish movement near the bottom from movement near the surface. Its results must not be used for live warnings, safety decisions or legal certification, and no license to use the software has been granted.

1. Engineers would use HydroFlow to study flood extent, water depth and arrival times, and to compare possible flood conditions.

2. They supply ground heights and describe how much water enters and leaves the area over time.

3. At an initially dry bridge site, read the time when the depth graph first rises above zero.

4. Change one input, such as incoming water, in a copy of the study and keep the original for comparison.

5. Numerical results should come from the physics calculation, based on published laws of physics, and the calculation should run on the user's computer.

6. It requires repeating the calculation at finer detail around the narrow passage, with the engineer choosing the desired precision and approving where to add detail.

7. Programs would check that water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; the physics calculation alone would supply the numbers.

8. Look for the result's data sources, assumptions, limits and any warnings.

9. No. The README says not to use results for live warnings, safety decisions or certification of legal requirements.

10. A reader can try the fictional bridge study, a lake calculation, a storage test and planned screen drawings. These can illustrate comparisons, calculated depths, saved files and a proposed workflow, but the invented bridge exercise cannot predict flooding at a real bridge.

Unfamiliar words or terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
