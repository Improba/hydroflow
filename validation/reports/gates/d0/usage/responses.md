# Revised installation instructions, reader responses

Text retained from each new reader, with headings and line breaks normalised.
The [installation records](install.json) verify the commands separately.

## D, gpt-6.2-sol

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. It is intended for offline studies that compare flood scenarios. Its planned calculations use ground heights, water flows, and published physics. The current example uses invented numbers to demonstrate how studies are saved. HydroFlow is unsuitable for live warnings, safety decisions, or regulatory approval.

1. Engineers would study flood extent, depth, and arrival times.
2. Ground heights and the amounts of water entering and leaving over time.
3. Find the first positive depth on the bridge’s depth-over-time graph, which starts before the water arrives.
4. Copy the study, change incoming flow in the copy, and keep the terrain and other conditions the same.
5. The physics calculation supplies all numerical results and should run on the engineer’s computer.
6. Recalculate the narrow passage in finer detail.
7. Programs would check that water is accounted for and compare results with known cases. Software agents would inspect the evidence and try the instructions.
8. Look for data sources, assumptions, and limits.
9. No. Those uses fall outside the project’s stated scope.
10. Run the Linux example to see how a study, its results, and its run record are saved. The fictional screens illustrate the planned workflow for reviewing conditions, graphs, and variants.

Vocabulary introduced without a definition: flood scenario, terrain, and river bed.

Clean-environment result: With Rust 1.93.1 and offline package sources, the build, validation, and first run all succeeded. The final output reported `"state":"completed"`.

## E, gpt-6.1-terra

HydroFlow aims to help engineers study where floodwater goes, its depth and arrival time. It is intended for offline engineering studies and comparisons of flood scenarios. Its planned calculations use terrain, water flows and physical laws. The project is still in development, and its example produces invented numbers rather than flood predictions. It is unsuitable for live warnings, safety decisions or regulatory approval.

1. Engineers would study flood extent, depth, timing and alternative conditions.
2. Ground heights and the amounts of water entering and leaving over time.
3. Examine a graph of water depth over time at the bridge.
4. Change the incoming water in a variant and keep the original study for comparison.
5. The physics calculation supplies the numbers and runs on the user's computer.
6. Repeat the calculation at finer detail around the passage.
7. Programs check water accounting and known cases; software agents inspect evidence and try instructions.
8. Check the data sources, assumptions and limits.
9. No, the README says it is unsuitable for those uses.
10. Run a small example and explore fictional screens to learn how studies are saved and comparisons might work.

Unfamiliar terms introduced before definition: none.

In a clean offline environment with Rust 1.93.1, the build, validation and first run all succeeded. The run reported `state: completed`.

## F, gpt-6-luna

HydroFlow aims to help engineers study where floodwater goes, how deep it gets, and when it arrives. Its intended users are engineers comparing flood scenarios using ground heights and water-flow information. A calculation is meant to account for water entering and leaving the study area, while finer detail around a narrow passage requires a finer calculation, not just a larger map. Results should be checked against known cases, carry their data sources, assumptions, and limits, and be reviewed with evidence. The project is in development and intended for offline studies; its example produces invented numbers and cannot predict floods, support live warnings, or approve safety or regulatory decisions.

1. Engineers studying where floodwater goes, how deep it gets, and when it arrives.
2. Ground heights, and how much water enters and leaves over time.
3. Use a graph of water depth over time that starts before the water arrives.
4. Change one condition, such as incoming water, and keep the original study as the comparison.
5. Numbers should come from the physics calculation; run the calculation on your computer.
6. Recalculate the area in finer detail around the narrow passage.
7. Programs check water accounting and compare against known cases. Software agents inspect evidence and try the instructions; the physics calculation supplies the numbers.
8. Check its data sources, assumptions, and limits.
9. No. It is for offline studies and is unsuitable for live warnings, safety decisions, or regulatory approval.
10. On Linux, build the programs, validate the dummy example, then run it. You can learn how a study is saved; its numbers are invented and cannot predict a flood.

Unfamiliar terms: variant (a copy of a study with a change); software agent (a program following instructions to perform a task); Git (a tool tracking project versions); Rust (the programming language); Cargo (Rust’s program building tool); terminal (where you type commands).

Actual trial: all three README commands succeeded in the clean, offline environment. The final run reported `state: completed`.
