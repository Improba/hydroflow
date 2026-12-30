HydroFlow aims to help engineers study where floodwater spreads, how deep it gets and when it arrives. Engineers would run studies in advance on their own computers, even without an internet connection. They could compare different flood conditions and repeat calculations in greater detail around narrow passages. The calculation averages water velocity over the full depth, so it cannot distinguish currents near the bottom from those near the surface. The project is still in development and must not be used for live warnings, safety decisions or regulatory approval.

1. Engineers would study how floods could affect places such as roads, schools and bridges.
2. They supply ground heights and the amounts of water entering and leaving the area over time.
3. At an initially dry bridge site, read the first time the depth graph rises above zero.
4. Copy the study and change only the condition being tested, such as incoming water flow. Keep the ground heights and other conditions the same, and preserve the original study for comparison.
5. Published laws of physics should supply the numerical results through a calculation running on the engineer’s own computer.
6. After calculating the whole valley, repeat the calculation around the passage using smaller patches of ground.
7. Programs would check that the water entering, leaving and remaining in the area adds up and compare calculations with known answers. Software agents would inspect the evidence and try the instructions. Only the physics calculation would produce the numerical results.
8. I would look for the data sources, assumptions and limits, including what might affect the predicted arrival time.
9. No. HydroFlow is for advance studies only.
10. Readers can save a fictional study to check file handling, calculate depths in an imaginary lake to see whether its surface stays level over an uneven bed, and inspect those depths over time in Studio. They can also explore drawings of the planned workflow using fictional data.

**Terms introduced before their definition:** “Lake bed” appears in the second Try it example and is defined later under Try a water calculation.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
