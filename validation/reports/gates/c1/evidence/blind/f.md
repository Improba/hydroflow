HydroFlow aims to help engineers study where floodwater goes, how deep it gets and when it arrives. Its intended users are engineers preparing flood studies in advance, using supplied ground heights and descriptions of water entering and leaving an area over time. The project aims to calculate the whole valley, then calculate a narrow passage in finer detail, and compare scenarios while retaining the original study. Numerical results are intended to come from published laws of physics, with programs checking water balance and comparing calculations against known cases. HydroFlow is in development, its results have limits, and it must not be used for live warnings, safety decisions or legal certification; the project has no granted software-use license.

Unfamiliar terms introduced before their definition: **variant** (a copy of a study with a change); **software agent** (a program that follows instructions to perform a task); **Git** (a tool that keeps track of project versions); **Rust** (the language used to write HydroFlow); **Cargo** (Rust’s tool for building programs); **packages** (parts into which the project groups its code); **terminal** (where you type commands); **Studio** (the local browser application).

1. Engineers would use HydroFlow to study floodwater’s spread, depth and arrival time, and compare scenarios such as different incoming water amounts.

2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.

3. At the dry bridge site, look for the time when the depth graph first rises above zero.

4. Make a variant and change the condition you want to compare, such as incoming water. Keep the original study and other conditions the same so the changed condition can be compared.

5. Numerical results should come from published laws of physics. The calculation should run on your own computer, including without an internet connection.

6. It requires calculating the whole valley and then repeating the calculation in finer detail around the narrow passage. Enlarging the picture alone does not add detail.

7. Programs would check that water adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions; only the physics calculation supplies the numbers.

8. Look for each result’s data sources, assumptions and limits.

9. No. The project says not to use it for live warnings, safety decisions or certifying that a project meets legal requirements.

10. Today, readers can run an invented-number Linux example to check how a study is saved, calculate a lake on an invented landscape, inspect a saved result in Studio, or explore fictional browser screens. They can learn how studies and saved runs work, see a lake calculation and compare results, inspect changing depth over time, and explore planned study steps; the invented examples and fictional screens do not predict floods or show real results.

**Try it commands, in order:**

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
