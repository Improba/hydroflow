HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its intended users are engineers preparing flood studies in advance, using ground heights and descriptions of water entering and leaving an area over time. The calculation runs on the engineer’s own computer, can work offline, and gets its numerical results from published laws of physics. The project is in development, and its model averages water speed and direction over the full depth, so it cannot describe how movement differs between the bottom and top. Its results are not for live warnings, safety decisions, or certifying legal compliance, and the README grants no license to use the software.

1. Engineers would use HydroFlow to study floodwater spread, depth at locations, arrival times, and how results change under different conditions.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. Read the time when the depth graph at the dry bridge site first rises above zero.
4. Copy the study as a variant, change just one input, keep the original, then compare the results.
5. Numerical results should come from published laws of physics; the calculation should run on the engineer’s own computer.
6. It requires calculating the whole valley, then repeating the calculation in finer detail around the narrow passage. Enlarging the picture alone does not add detail.
7. Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents can inspect the evidence and try the instructions; only the physics calculation supplies the numbers.
8. Look for each result’s data sources, assumptions, limits, and any warnings.
9. No. The project is for studies prepared in advance, not live warnings, safety decisions, or legal compliance certification.
10. A reader can build the programs, validate the example, and run it using the three commands below. The example checks saving and running a made-up study; its output can show `completed` and create a run folder with the study, results, and run record. The README also describes trying a fictional lake calculation and inspecting its saved depths in Studio.

**Unfamiliar terms introduced before their definition:** `variant` is defined as a copy of a study with a change; `software agent` is defined as a program that follows instructions to perform a task.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
