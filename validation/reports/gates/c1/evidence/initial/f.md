HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. Engineers provide ground heights and describe how much water enters and leaves over time, then calculate locally using published laws of physics. It supports offline comparisons between a study and variants, with finer detail around narrow passages requiring a finer calculation rather than a larger map. Programs check water balance and compare known cases, while software agents inspect evidence and instructions, and each result identifies its data sources, assumptions and limits. It is in development and unsuitable for live warnings, safety decisions or regulatory approval; today's examples include invented-number studies, a lake calculation, saved result inspection and fictional planned screens.

1. Engineers studying floodwater, roads, depths and arrival times.
2. Ground heights and how much water enters and leaves the area over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Change one condition, such as incoming water, and keep the original study as the comparison baseline.
5. Numerical results should come from published laws of physics, and the calculation should run on your own computer.
6. Repeat the calculation in finer detail around the narrow passage.
7. Programs check water balance and compare results with known cases; software agents inspect the evidence and try instructions, while only the physics calculation supplies numbers.
8. Check the result's data sources, assumptions and limits.
9. No. It is for offline studies, not live warnings, safety decisions or regulatory approval.
10. You can try invented-number study saving, an invented-lake calculation, opening saved results in the local Studio, or fictional planned screens. They can teach how studies are saved, how a lake behaves on an uneven bed, how to inspect a saved calculation, and the planned study steps; fictional screens cannot calculate or show real results.

Unfamiliar terms introduced before definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
