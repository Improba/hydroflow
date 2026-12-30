HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would provide ground heights and describe how much water enters and leaves over time, then calculate water movement on their own computer. The project is in development and its examples use invented inputs, so they cannot predict floods at real locations. It is intended for studies prepared in advance, not live warnings, safety decisions, or legal certification. Its numerical results are to come from published laws of physics, with programs checking water balance and comparing calculations against known cases.

**Terms introduced before their definition:** none.

1. Engineers studying floods could use HydroFlow to examine where water spreads, its depth, and when it arrives.
2. Ground heights, and how much water enters and leaves the area over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Copy the study, change one thing such as incoming water, and keep the original for comparison.
5. Numerical results should come from published laws of physics; the calculation should run on your own computer.
6. It requires calculating the whole valley, then repeating the calculation in finer detail around the narrow passage. Enlarging the picture alone does not add detail.
7. Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; only the physics calculation supplies the numbers.
8. Check the result’s data sources, assumptions, and limits, and check for warnings.
9. No. The project says not to use results for live warnings, safety decisions, or legal certification.
10. Today, a reader can run the three-command installation test below. It checks that made-up values can be saved, not water movement or flood predictions; a completed state means the storage test worked.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
