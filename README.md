# HydroFlow

HydroFlow aims to help engineers find out where floodwater goes, how deep it gets and when it arrives.

![A study starts with ground heights and water flows, then compares two sets of conditions.](validation/usage/readme/study.svg)

*The diagram compares two possible floods. It contains no calculated results.*

## What could you learn?

Imagine a river rising beside a village.

- **Which roads would flood?** A map would show where the water spreads.
- **How deep would it get near the school?** The map would show the greatest depth reached there.
- **When would the water reach the bridge?** Read the time when the depth graph first rises above zero at the dry bridge site.
- **What if less water came down the river?** Two maps would show which streets would stay dry under the changed conditions.

## How would it work?

You would supply the ground heights and describe how much water enters and leaves the area over time.
Your own computer would calculate how the water moves.
Every numerical result would come from published laws of physics.
For example, the calculation must account for water that enters the area but has yet to leave.

Think of a road map of a valley and a street map of one village.
The aim is to calculate the whole valley, then repeat the calculation in finer detail around a narrow passage.
Enlarging the picture alone cannot reveal more detail.

A **variant** is a copy of a study with a change.
You could change the incoming water in the copy and compare the two results without losing the original.

## How would you judge a result?

Programs would check that the water adds up and compare answers with cases whose results are already known.
A **software agent** is a program that follows instructions to perform a task.
Agents would inspect the evidence and try the instructions. Only the physics calculation supplies the numbers.
Each result would identify its data sources, assumptions and limits.
HydroFlow is for studies you prepare in advance. You can run them on your computer without an internet connection.
Do not use the results to issue live warnings, make safety decisions or certify that a project meets legal requirements.

## Try it

There are four ways to explore HydroFlow today.
The first three use Linux, the software that manages your computer in these examples.

1. **Save a test study.** The first example uses made-up numbers to test how files are saved. It makes no prediction about water.
2. **Calculate a lake at rest.** The landscape is imaginary. HydroFlow uses physics to calculate the water depth above each part of the lake bed.
3. **Read the calculated depths.** The Studio is a browser application on your computer. It opens the files saved by the lake calculation.
4. **Preview the planned screens.** These separate drawings use fictional data. They show how an engineer could work through a study.

### Save your first study

Start with a local copy made with Git, a tool that keeps track of project versions.
Rust is the language used to write HydroFlow. Use version 1.93.1 with Cargo, its tool for building programs.
You also need Linux tools that turn code written in another language, C, into programs your computer can run.
The project groups its code into parts called **packages**.
The first command downloads any missing code and builds the programs in this folder.
The second checks the example. The third runs it.

Open a terminal, where you type commands, in the top folder of the project.
The options select what to build and where to save your study.

- `--locked` keeps the package versions chosen by the project.
- `--profile ci` uses the project's test settings.
- Each `-p` selects a package. `--bins` builds the programs you can run.
- `--root` sets the folder for saved runs.

Run these commands in order.

```sh
cargo build --locked --profile ci -p hydroflow-app -p hydroflow-cli --bins
target/ci/hydroflow validate crates/hydroflow-model/examples/dummy.json
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/dummy.json
```

Look for `completed` beside `state` in the last command's output.
Each run has its own folder under `.work/runs`, with the study, results and a record of how it ran.

### Try a water calculation

The [lake guide](docs/guides/cli.md#run-and-compare-the-example) shows how to run and compare two calculations using the same invented landscape.
The lake bed is the ground under the water. A lake starts still above an uneven bed. The surface should stay level even where the water is deeper.

HydroFlow calculates how water moves across each small patch of ground.
It describes the water's speed and direction using an average over the full depth.
It cannot tell you how fast the water moves near the bottom compared with the top.
This lake uses the first calculation method. For a new study, use the [newer method](docs/science/models/staggered.md), which is still experimental.
Copy the [channel example](crates/hydroflow-model/examples/channel.json) to begin.
The [checks and limits](docs/science/limits.md) explain why a flood could arrive earlier or later than a calculation suggests.

### Inspect a saved result

Follow the [Studio guide](docs/guides/run-list.md) to start the application on your computer.
Choose **Run history**, open a saved calculation and select a patch of ground.
Move the time control to see how the depth there changes.
**Plan** shows the area from above. **Relief** tilts the view to show the shape of the ground.
Both views use the same calculation. You can use the map without an internet connection.

### Explore the planned screens

Open [the example screens](docs/design/mockups/index.html) from a local copy of this project in a browser.
These pages contain only drawings and made-up values. Use the Studio above to inspect your calculated lake results.

1. Start with the example of a dam breaking.
2. Open **Terrain**, the page about ground heights, and review the assumption about the river bed.
3. Review the conditions, then follow the example through to the list of calculations.
4. Read which graph would show when water reaches the bridge.
5. Compare the original with a variant and review what changed at the dam.

## Project status

HydroFlow is in development. See the [product description and current status](docs/PRODUCT.md).

## Where to go next

| If you want to | Start here |
|---|---|
| Explore the project | [Documentation guide](docs/README.md) |
| Plan an engineering study | [Example studies and workflows](docs/design/journeys.md) |
| Examine the scientific checks | [Verification methods](docs/testing.md) |
| Contribute code or documentation | [Contributor guide](AGENTS.md) |
| Review progress | [Roadmap](docs/plans/README.md) |

## License and contact

HydroFlow is a working name. No license to use the software has been granted.
The project has no public contact address yet.
