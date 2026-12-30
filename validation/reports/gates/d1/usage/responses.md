## Reader G

HydroFlow is a project in development for engineers studying floods offline. It aims to show where floodwater goes, how deep it gets, and when it arrives. Engineers could compare scenarios by changing an input and rerunning the calculation. The model averages water speed and direction over the full depth, so it cannot show how the current differs between the surface and the riverbed. HydroFlow is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it reaches places such as roads, schools, and bridges.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. Look at the graph of water depth over time at the bridge and find the first point where the depth rises above zero.
4. Copy the study and change the incoming water in the copy. Keep the terrain and all other settings the same, then compare both results.
5. The numerical results should come from a calculation based on published laws of physics, running on the engineer’s own computer.
6. Rerun the calculation around the narrow passage using smaller patches of ground.
7. Programs would check that the water balance adds up and compare answers with cases whose results are already known. Software agents would inspect the evidence and try the instructions. The physics calculation supplies the numbers.
8. Look for the data sources, assumptions, and limits alongside the result.
9. No. HydroFlow is intended for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.
10. On Linux, you can build and run a small example with invented numbers to see how a study and its results are saved. The lake example lets you compare water calculations and check whether a still lake stays level over an uneven bed. The fictional screens illustrate the planned workflow for reviewing assumptions, finding the bridge graph, and comparing study variants.

Unfamiliar terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader H

HydroFlow aims to help engineers study where floodwater goes, how deep it becomes, and when it arrives. It is intended for offline studies and comparisons of flood scenarios. Its calculations use ground heights, water flows, and published laws of physics. It is in development and cannot be used for live warnings, safety decisions, or regulatory approval. No license to use the software has been granted.

1. Engineers would use it to study flood extent, depth, arrival times, and alternative conditions.
2. Ground heights and the amounts of water entering and leaving over time.
3. Examine a graph of water depth over time at the bridge, starting before the water arrives.
4. Change the incoming water in a variant and keep the original study for comparison.
5. The physics calculation supplies the numbers and runs on the user's computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs would check water accounting and compare results with known cases; software agents would inspect the evidence and try the instructions.
8. The result's data sources, assumptions, and limits.
9. No.
10. A reader can run an example on Linux to check the software and see how a study is saved. Its invented numbers cannot predict a flood. The README also describes a water calculation and fictional planned screens.

Unfamiliar terms introduced before definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader I

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would supply ground heights and describe how much water enters and leaves over time, then compare a study with a variant that changes a condition such as incoming water. The calculation is intended to cover a whole valley and then use finer detail around a narrow passage, with maps and graphs showing flood extent, depth, and arrival time. Programs would check water totals and compare answers with known cases, while software agents would inspect evidence and try instructions; each result should identify its data sources, assumptions, and limits. HydroFlow is in development for offline studies only, cannot predict a flood from its current example, and is unsuitable for live warnings, safety decisions, or regulatory approval; no license has been granted.

1. Engineers studying floods, to learn where water goes, how deep it gets, and when it arrives.
2. Ground heights, and how much water enters and leaves over time.
3. Check a graph of water depth over time, starting before the water arrives.
4. Change one condition, such as incoming water, in a variant, and compare it with the original while keeping the original unchanged.
5. The physics calculation supplies the numbers; it should run on your computer.
6. Use finer detail around the narrow passage and repeat the calculation. Enlarging the map alone does not add detail.
7. Programs check that water adds up and compare answers with known cases. Software agents inspect evidence and try the instructions; the physics calculation supplies all numbers.
8. Look for its data sources, assumptions, and limits.
9. No. It is for offline studies, not live warnings or safety or regulatory decisions.
10. On Linux, run a small example to check that the software works and see how a study is saved. It produces invented numbers and cannot predict a flood.

Unfamiliar terms introduced before definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader J

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Engineers would compare scenarios by changing inputs and examining the resulting maps and graphs. Their own computers would calculate water movement using published laws of physics. The calculation uses water speed and direction averaged over the full depth. HydroFlow is in development and is intended for offline studies only, with live warnings, safety decisions, and regulatory approval outside its scope.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it reaches specific places.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. Read the first time the depth graph rises above zero at the initially dry bridge site.
4. Copy the study and change the incoming water in the copy. Keep the original and use the same ground heights and other conditions in both studies.
5. The numerical results should come from published laws of physics, and the calculation should run on the engineer’s own computer.
6. Repeat the calculation in finer detail around the narrow passage after calculating the whole valley.
7. Programs would check that the water adds up and compare answers against cases with known results. Software agents would inspect the evidence and try the instructions.
8. Look for the data sources, assumptions, and limits that accompany the result.
9. No. HydroFlow is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.
10. You can run a small Linux example with invented numbers to see how a study is checked and saved, use the invented lake to see whether its surface stays level over an uneven bed, and explore fictional screens to learn the steps of a planned study.

Unfamiliar terms introduced before their definition: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader K

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. It is intended for offline engineering studies comparing flood conditions. Calculations would run on the user's computer using ground heights and water flows. The project is in development and its current examples use invented or fictional data. It is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would study floodwater extent, depth, and arrival times.
2. Ground heights and the amounts of water entering and leaving over time.
3. Find when the depth graph first rises above zero at the dry bridge site.
4. Change the incoming water in a copy and keep the original and other conditions unchanged.
5. Numerical results should come from published laws of physics, calculated on the user's own computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs would check that water adds up and compare answers with known cases; software agents would inspect evidence and try instructions, while the physics calculation supplies the numbers.
8. Check the data sources, assumptions, and limits.
9. No, it is unsuitable for those uses.
10. A reader can run an invented example to see how a study is saved, calculate an invented lake, or explore fictional planned screens.

Unfamiliar terms: none.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader L

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its audience is engineers planning offline flood studies. They supply ground heights and describe how much water enters and leaves over time. Their own computer calculates water movement using published laws of physics, with checks against known cases. The project is in development, and its results are unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it arrives.
2. Ground heights and how much water enters and leaves the area over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Change the incoming water in a variant, while keeping the original study and other conditions the same.
5. Numerical results should come from published laws of physics, and the calculation should run on your own computer.
6. Calculate the whole valley, then repeat the calculation in finer detail around the narrow passage. Enlarging the picture alone cannot reveal more detail.
7. Programs would check that water adds up and compare answers with known cases. Software agents would inspect the evidence and try instructions; only the physics calculation supplies numbers.
8. Look for each result's data sources, assumptions, and limits.
9. No. It is for offline studies and is unsuitable for live warnings or safety or regulatory decisions.
10. Today, a reader can run a small Linux example with invented numbers to check how a study is saved, calculate a lake on an invented landscape, or explore fictional browser screens. They can learn how studies are saved, how water behaves on the example landscape, or the steps in a planned study; these cannot predict a flood or show real results.

Unfamiliar terms: variant, software agent, Git, Rust, Cargo, Linux, C, package, terminal.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader M

HydroFlow is a project in development for engineers studying floods. It aims to show where floodwater goes, how deep it gets, and when it arrives. Engineers would use it to compare scenarios and repeat calculations in finer detail around places such as a narrow passage. Its water calculation describes speed and direction averaged over the full depth. HydroFlow is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it arrives at places such as roads, schools, and bridges.
2. The engineer supplies ground heights and describes how much water enters and leaves the area over time.
3. Find the first time the depth graph rises above zero at the initially dry bridge site.
4. Copy the study into a variant and change the incoming water in that copy. Keep the original and hold the other inputs and settings fixed for the comparison.
5. The numbers should come from a calculation based on published laws of physics, running on the engineer’s own computer.
6. Repeat the water calculation in finer detail around the passage so the calculation can resolve what happens there.
7. Programs would check that the water adds up and compare answers with cases whose results are known. Software agents would inspect the evidence and try the instructions. The physics calculation supplies the numbers.
8. Look for each result’s data sources, assumptions, and limits.
9. No. HydroFlow is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.
10. Today you can run a Linux example with invented numbers to see how a study is saved, try a lake calculation on invented terrain to check whether still water stays level over an uneven bed, and explore fictional browser screens to see how a planned study would work.

Unfamiliar terms

none

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader N

HydroFlow aims to help engineers study where floodwater goes, its depth and arrival time. It is intended for offline engineering studies that compare flood scenarios. Its calculations run on the user's computer and are intended to use published laws of physics. It is in development and offers examples and fictional screens to explore. It is unsuitable for live warnings, safety decisions or regulatory approval, and no software license has been granted.

1. Engineers would use it to study floodwater spread, depth and arrival times.
2. Ground heights and the amounts of water entering and leaving over time.
3. Find when the depth graph first rises above zero at the dry bridge site.
4. Change the incoming water in a copy and keep the original and other conditions the same.
5. Numerical results should come from published laws of physics, calculated on the user's own computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs would check water accounting and compare with known cases; software agents would inspect evidence and try instructions, while the physics calculation supplies the numbers.
8. Check the data sources, assumptions and limits.
9. No, it is unsuitable for those uses.
10. A reader can run an invented study-saving example, calculate an invented lake, and explore fictional screens. These show how a study is saved, how the lake calculation behaves, and the planned study steps.

Unfamiliar terms: none

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

## Reader O

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its audience is engineers planning offline flood studies. An engineer supplies ground heights and describes how much water enters and leaves over time, then the engineer's own computer calculates water movement using published laws of physics. The project can compare scenarios, check that water adds up, and compare answers with known cases, but its results depend on identified data sources, assumptions, and limits. It is in development and is unsuitable for live warnings, safety decisions, or regulatory approval; today's examples use invented or fictional data and cannot predict a flood.

1. Engineers would use HydroFlow to study where floodwater goes, its depth, and when it arrives.
2. Ground heights and how much water enters and leaves over time.
3. Read the time when the depth graph first rises above zero at the dry bridge site.
4. Change the incoming water in a variant, keeping the rest of the study the same.
5. Numerical results should come from published laws of physics, and the calculation should run on your own computer.
6. Repeat the calculation in finer detail around the narrow passage, with a more detailed calculation of the area.
7. Programs would check that water adds up and compare answers with known cases. Software agents would inspect evidence and try instructions; only the physics calculation supplies the numbers.
8. Look alongside it for its data sources, assumptions, and limits.
9. No. It is for offline studies, not live warnings or safety or regulatory decisions.
10. Today, a reader can run an invented-number example to check saving a study, calculate an invented lake, or explore fictional planned-study screens. The first example cannot predict a flood, the lake uses an invented landscape, and the screens do not calculate or show real results.

Unfamiliar terms: variant, software agent, Git, Rust, Cargo, packages, `--locked`, `--profile ci`, `-p`, `--bins`, `--root`.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```
