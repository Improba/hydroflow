HydroFlow is an in-development tool for engineers studying where floodwater goes, how deep it gets, and when it arrives.
It is intended to let engineers compare changes in flood conditions while preserving the original study.
The calculations would run on the engineer’s own computer and use published laws of physics.
The water calculation averages velocity over the full depth, so it cannot show how speed varies between the surface and the bed.
HydroFlow is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would use HydroFlow to study where floodwater spreads, its maximum depth at places such as a school, and its arrival time at places such as a bridge.
2. The engineer supplies the ground heights and the amounts of water entering and leaving the area over time.
3. At an initially dry bridge site, read the first time the depth graph rises above zero.
4. Copy the study and change the incoming water in the copy, keeping the original study and other conditions the same for comparison.
5. The numbers should come from calculations based on published laws of physics, run on the engineer’s own computer.
6. Recalculate the water movement in finer detail around the narrow passage after calculating the wider valley. Zooming in on the existing map leaves the underlying calculation at its original level of detail.
7. Programs would check that the water adds up and compare answers against cases with known results. Software agents would inspect the evidence and try the instructions. The physics calculation supplies all the numerical results.
8. Look for the data sources, assumptions, and limits alongside the result.
9. No. HydroFlow is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.
10. A reader can run an invented Linux example to see how a study is saved, calculate a lake on invented terrain to see whether its surface stays level over an uneven bed, inspect a saved result in the Studio to see how depth changes over time, and explore fictional screens to learn the steps of a planned study.

Potentially unfamiliar terms used without a definition include “offline,” “regulatory approval,” and “terrain.”

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
