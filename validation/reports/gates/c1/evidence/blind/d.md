HydroFlow aims to help engineers study where floodwater spreads, how deep it gets and when it arrives. Engineers can use it to compare flood conditions in studies prepared in advance and run on their own computers without an internet connection. The calculation averages water speed and direction over the full depth, and actual floodwater may arrive earlier or later than predicted. Its results cannot be used for live warnings, safety decisions or certification that a project meets legal requirements. HydroFlow is still in development, and no license to use the software has been granted.

1. Engineers would use HydroFlow to study which places flood, how deep the water gets and when it reaches specific locations.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. At the initially dry bridge site, read the first time the water depth graph rises above zero.
4. Keep the original study and change only the incoming water in a copy. Use the same ground heights and keep the other conditions fixed.
5. The numerical results should come from a calculation based on published laws of physics, run on the engineer’s own computer.
6. Calculate the whole valley, then repeat the calculation on smaller patches of ground around the narrow passage.
7. Programs would check that the water entering, leaving and remaining in the area adds up, and compare the results with cases whose answers are already known. Software agents, programs that follow instructions to perform tasks, would inspect the evidence and try the instructions. The physics calculation supplies all the numerical results.
8. Look for the data sources, assumptions and limits that accompany the result.
9. No. HydroFlow is intended for studies prepared in advance. Live warnings, safety decisions and certification of legal compliance are outside its intended use.
10. You can run an example with invented numbers to see how a study is saved, calculate what happens to a lake on invented terrain and check whether its surface stays level, inspect how depth changes over time in a saved result using the local browser application called Studio, or explore fictional screens to see how a planned study would work.

**Unfamiliar terms introduced before their definition:** none

**Try it commands**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
