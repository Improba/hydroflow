HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. It is intended for studies prepared in advance and run on the user’s own computer, including without an internet connection. The project is in development and offers examples of saving a study, calculating an imaginary lake, inspecting results and previewing planned screens. Its water calculation uses depth-averaged speed and direction, so it cannot distinguish movement near the bottom from movement near the surface. Its results must not be used for live warnings, safety decisions or legal certification, and no license to use the software has been granted.

1. Engineers would use HydroFlow to study flooding, including its extent, depth and arrival time.
2. They supply ground heights and describe how much water enters and leaves the area over time.
3. At the initially dry bridge site, find when the depth graph first rises above zero.
4. Change the incoming water in a copy of the study, keep the original and the other conditions unchanged, then compare the results.
5. The numerical results should come from published laws of physics, and the calculation should run on the user’s computer.
6. It requires repeating the calculation at finer detail around the narrow passage.
7. Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; the physics calculation alone would supply the numbers.
8. Look for the result’s data sources, assumptions and limits.
9. No. The README says not to use the results for live warnings, safety decisions or legal certification.
10. A reader can try saving a study with made-up numbers, calculating an imaginary lake at rest, inspecting its saved depths in Studio, and exploring planned screens with fictional data. These examples show how studies are saved, how calculated depth can be inspected and how a future workflow could look; the file-saving example makes no prediction about water.

Terms introduced before their definition: **variant** (in question 4), **software agent** (in question 7).

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
