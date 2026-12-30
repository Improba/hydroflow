HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. Its intended audience is engineers preparing flood studies, who would supply ground heights and water entering and leaving over time. The project is in development and calculates water movement on a computer using published laws of physics, with checks against known cases. Results should be reviewed with their data sources, assumptions and limits, and the calculation cannot resolve how speed varies from the bottom to the top of the water. It is for studies prepared in advance, not live warnings, safety decisions or legal certification, and the project has no granted software-use license.

1. Engineers would use HydroFlow to study where floodwater spreads, its depth and arrival time, and differences between changed conditions.
2. The engineer supplies ground heights and describes how much water enters and leaves over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Change one condition, such as incoming water, in a variant while keeping the original study and other conditions the same.
5. Numerical results should come from published laws of physics, and the calculation should run on your own computer.
6. It requires calculating the whole valley, then repeating the calculation in finer detail around the narrow passage; enlarging the picture alone cannot add detail.
7. Programs would check that water adds up and compare answers with known cases. Software agents inspect evidence and try instructions; only the physics calculation supplies numbers.
8. Look alongside each result for its data sources, assumptions and limits.
9. No. It is for studies prepared in advance, not live warnings, safety decisions or legal certification.
10. Today, readers can run an invented-number example to check study saving, calculate an invented lake, inspect a saved result in Studio, or explore fictional planned screens. They can learn how studies are saved, how the lake calculation behaves, how to inspect depth over time, and how a planned study might proceed; the fictional screens do not calculate or show real results.

Unfamiliar words or terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
