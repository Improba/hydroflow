# Independent reader responses

Text retained from each reader, with headings and line breaks normalised.
The [installation records](install.json) verify the commands separately.

## A, gpt-6.2-sol

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. It would calculate water movement from terrain and water flow information on the engineer’s computer. Engineers could compare scenarios and repeat a calculation in finer detail around a narrow passage. The project is in development, and its runnable example uses invented numbers to demonstrate how studies are saved. HydroFlow is intended for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would study flood extent, depth, and arrival times.
2. Ground elevations and how much water enters and leaves over time.
3. Read the bridge’s depth-over-time graph and find when the depth first rises above zero.
4. Copy the study, change the incoming flow, and hold the terrain and other conditions fixed.
5. The numbers should come from a physics calculation running on the engineer’s computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs would check that water balances and compare results with known cases. Software agents would inspect the evidence and try the instructions.
8. Look for data sources, assumptions, and limitations.
9. No. The project is for offline studies only.
10. Run the Linux example to see how a study, its results, and its run record are saved. The fictional screens illustrate the planned workflow for reviewing and comparing scenarios.

**Unexplained command vocabulary**

`--locked`, `--profile ci`, `-p`, `--bins`, and `--root`.

**Installation and first run**

The README’s build, validation, and run commands all succeeded in the offline test container with Rust 1.93.1. The first run reported `"state":"completed"`.

## B, gpt-6.1-terra

HydroFlow aims to help engineers study where floodwater goes, its depth and arrival time. It is intended for offline studies and comparisons of flood scenarios. Its planned calculations use ground heights, water flows and physical laws. The project is in development, and its example produces invented numbers rather than flood predictions. It is unsuitable for live warnings, safety decisions or regulatory approval.

1. Engineers studying flooding and comparing scenarios.
2. Ground heights and water entering and leaving over time.
3. Read a graph of water depth over time at the bridge, beginning before arrival.
4. Change incoming water in a copy and keep the original and other conditions for comparison.
5. The physics calculation supplies the numbers and runs on the user's computer.
6. Repeat the calculation in finer detail around the passage.
7. Programs check water accounting and known cases; software agents inspect evidence and try instructions.
8. Data sources, assumptions and limits.
9. No.
10. Run a small invented example to check the software and learn how a study is saved; explore fictional planned screens.

Vocabulary: Cargo, profile, bins, CLI, schema version.

The build, validation and first run all succeeded in the supplied test environment. The run reported `state: completed`.

## C, gpt-6-luna

HydroFlow is intended to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its audience is engineers planning offline flood studies. An engineer supplies ground heights and describes how much water enters and leaves over time, and the computer calculates how the water moves. The project aims to compare scenarios, refine calculations around narrow passages, and check results against known cases. It is still in development, and its example produces invented numbers, so it cannot predict floods or support live warnings, safety decisions, or regulatory approval.

1. Engineers would use HydroFlow to study where floodwater spreads, how deep it gets, and when it arrives.
2. Ground heights and how much water enters and leaves over time.
3. Look at a graph of water depth over time, starting before the water arrives.
4. Change one condition, such as incoming water, in a study copy; keep the original for comparison.
5. Numerical results should come from the physics calculation; it should run on your computer.
6. Recalculate the area in finer detail around the narrow passage.
7. Programs would check that water adds up and compare answers with known cases. Software agents inspect the evidence and try the instructions; the physics calculation supplies the numbers.
8. Check the result’s data sources, assumptions, and limits.
9. No. It is for offline studies and is unsuitable for those uses.
10. On Linux, build the programs, validate the dummy example, and run it. You can learn that the software works and see how a study is saved; the invented numbers cannot predict a flood.

**Unfamiliar terms:** variant, software agent, Git, Rust, Cargo.

**Try it result:** All three commands succeeded. The build used Rust 1.93.1; validation succeeded; the first run reported `state: completed`.
