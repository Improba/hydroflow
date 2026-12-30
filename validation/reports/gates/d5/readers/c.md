HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its audience is engineers preparing flood studies in advance. Engineers supply ground heights and describe how much water enters and leaves over time, then calculate on their own computer using published laws of physics. The project is in development, and its results identify their data sources, assumptions, and limits; calculations can be run without an internet connection. It is not for live warnings, safety decisions, or certifying legal requirements.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it arrives.
2. Ground heights, and how much water enters and leaves the area over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Make a copy of the study and change one condition, such as incoming water, while keeping the original and other conditions the same.
5. Numerical results should come from published laws of physics; the calculation should run on your own computer.
6. You need to calculate the whole valley, then repeat the calculation in finer detail around the narrow passage. Enlarging the picture alone cannot reveal more detail.
7. Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; only the physics calculation supplies the numbers.
8. Look for the data sources, assumptions, and limits identified with each result, and consult the checks and limits when judging it.
9. No. It is for studies prepared in advance, not live warnings, safety decisions, or legal certification.
10. Today, a reader can save a test study, calculate an imaginary lake at rest, inspect the calculated depths in Studio, and preview planned screens with fictional data. The test study checks file saving and makes no prediction about water; the lake example shows calculated depths, and Studio lets you inspect how depth changes over time.

Unfamiliar terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
