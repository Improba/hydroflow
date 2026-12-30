HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. It is intended for studies prepared in advance and run on the engineer’s own computer. The project is in development, and its planned comparisons and checks should not be mistaken for calculated results in the introductory diagram. Its water model averages speed and direction over the full depth, so it cannot show differences between the bottom and the surface. No license to use the software has been granted, and its results must not be used for live warnings, safety decisions or legal certification.

1. Engineers would use HydroFlow to study flooding, including where water spreads, its greatest depth and when it arrives.
2. They supply ground heights and how much water enters and leaves the area over time.
3. At a bridge site that starts dry, find the time when its depth graph first rises above zero.
4. Change the incoming water in a copy of the study and keep the original conditions for comparison.
5. Numerical results should come from published laws of physics, calculated on the user’s own computer.
6. It requires repeating the calculation at finer detail around the passage.
7. Programs would check that water adds up and compare answers with cases whose results are known. Software agents would inspect the evidence and try the instructions; the physics calculation alone supplies the numbers.
8. Check the result’s data sources, assumptions and limits.
9. No. The README says not to use the results for live warnings, safety decisions or legal certification.
10. A reader can run an invented example to see how a study is saved, calculate a lake on an invented landscape, inspect a saved result in Studio, or explore fictional planned screens. The saved-study example cannot predict a flood, and the fictional screens cannot calculate or display real results.

Unfamiliar terms introduced before their definition: **scenario**.

The three commands from “Try it,” in order:

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
