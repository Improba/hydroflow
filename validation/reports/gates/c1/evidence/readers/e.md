HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. It is intended for studies prepared in advance and run on the engineer's own computer. It is in development and offers several examples to explore today. Its calculations average water speed and direction over the full depth and cannot show differences between the bottom and the surface. Its results must not be used for live warnings, safety decisions, or legal certification.

1. Engineers would use HydroFlow to study flood extent, depth, and arrival times.
2. Ground heights and the amounts of water entering and leaving the area over time.
3. Find when the depth graph first rises above zero at the initially dry bridge site.
4. Change the incoming water in a variant and keep the original study and other conditions unchanged.
5. Numerical results should come from published laws of physics, calculated on the user's own computer.
6. It requires repeating the calculation in finer detail around the passage.
7. Programs would check water accounting and compare results with known cases; software agents would inspect evidence and try instructions, while the physics calculation supplies the numbers.
8. Check the data sources, assumptions, and limits identified with the result.
9. No, it must not be used for live warnings, safety decisions, or legal certification.
10. A reader can run an invented study-saving example, calculate an invented lake, inspect a saved result in Studio, and explore fictional planned screens. These demonstrate saved studies, a water calculation, result viewing, and planned workflows, respectively; the first example cannot predict a flood and the fictional screens cannot calculate or display real results.

Unfamiliar terms introduced before their definition: scenario, variant, software agent, Studio, Git, Rust, Cargo, packages.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
