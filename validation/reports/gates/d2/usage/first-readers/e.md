HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. It is intended for studies prepared in advance and run on the engineer’s own computer. The project is in development and aims to calculate a whole valley and then repeat the calculation in finer detail where needed. Its water model uses speed and direction averaged over the full depth, so it cannot distinguish movement near the bottom from movement near the top. Its results must not be used for live warnings, safety decisions or legal certification, and no license to use the software has been granted.

1. Engineers would use HydroFlow to study flooding, including its extent, depth and arrival time.
2. They supply ground heights and describe how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the time when the depth graph first rises above zero.
4. Change one input, such as incoming water, and keep the original study for comparison.
5. Every numerical result should come from published laws of physics, with the calculation running on the user’s computer.
6. It requires repeating the calculation in finer detail around the passage, with the engineer choosing the desired precision and approving where to add detail.
7. Programs would check that water adds up and compare answers with known cases. Software agents would inspect the evidence and try the instructions, while the physics calculation supplies the numbers.
8. Check the data sources, assumptions, limits and any warnings.
9. No. The README says not to use the results for live warnings, safety decisions or certification of legal compliance.
10. A reader can try Studio’s fictional bridge study, a file-saving example, a lake-at-rest calculation, saved result views and planned screen drawings. These show how to compare runs, save and inspect results, or explore a possible workflow, but the invented examples do not predict real flooding.

Terms introduced before their definition:

- **Lake bed**, mentioned in the examples before it is defined as the ground under the water.
- **Studio**, introduced before it is identified as an application.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
