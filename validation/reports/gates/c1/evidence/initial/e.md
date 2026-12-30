HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. It is intended for offline studies and comparison of flood scenarios. Its calculations use ground heights, water flows, and published laws of physics. It is in development and cannot be used for live warnings, safety decisions, or regulatory approval. No license to use the software has been granted.

1. Engineers would study floodwater extent, depth, arrival times, and changes between scenarios.
2. Ground heights and the amounts of water entering and leaving over time.
3. Find when the depth graph first rises above zero at the initially dry bridge site.
4. Change the incoming water in a variant and keep the original study and other conditions for comparison.
5. Numerical results should come from the physics calculation using published laws, running on the user's own computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs would check water accounting and compare results with known cases; software agents would inspect evidence and try instructions, while the physics calculation supplies the numbers.
8. Check the data sources, assumptions, and limits.
9. No, it is unsuitable for those uses.
10. A reader can save an invented example, calculate an invented lake, inspect a saved result in Studio, or explore fictional planned screens. These demonstrate saved studies, calculations, result inspection, and planned workflows, but the first example cannot predict a flood and the fictional screens cannot calculate or display real results.

Unfamiliar terms introduced before definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
