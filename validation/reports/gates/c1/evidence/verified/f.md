HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would provide ground heights and describe how much water enters and leaves over time, then run calculations on their own computer. The project is intended for studies prepared in advance and can run without an internet connection. Its results come from published laws of physics and identify their data sources, assumptions, and limits. HydroFlow is in development, has no granted software-use license, and must not be used for live warnings, safety decisions, or legal certification.

**1.** Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it reaches places such as a bridge.

**2.** The engineer supplies ground heights and how much water enters and leaves the area over time.

**3.** Open a depth graph for the dry bridge site and find when its depth first rises above zero.

**4.** Make a copy of the study, change the incoming water in that variant, and compare it with the original while keeping the other conditions the same.

**5.** Numerical results should come from published laws of physics. The calculation should run on the engineer’s own computer.

**6.** Calculate the whole valley, then repeat the calculation in finer detail around the narrow passage. Enlarging the picture alone does not add detail.

**7.** Programs would check that the water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; only the physics calculation supplies the numbers.

**8.** Look for the data sources, assumptions, and limits identified alongside each result.

**9.** No. The project is for studies prepared in advance, not live warnings, safety decisions, or certifying legal requirements.

**10.** A reader can save a test study using made-up numbers, calculate a lake at rest over an imaginary landscape, inspect the calculated depths in the local Studio, and preview fictional planned screens. The test study makes no water prediction; the lake example can show calculated depths and how a selected patch changes over time.

**Unfamiliar terms introduced before their definition:** variant, software agent.

**Try it commands, in order:**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
