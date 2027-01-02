# HydroFlow

HydroFlow calculates where floodwater goes, how deep it gets and when it arrives.
It is for engineers and researchers who study rivers, floods and dam breaks, and it runs on your own computer.

**It is experimental. Do not use it to decide whether people or buildings are safe.**

![Map of an invented valley, with the river spreading over both banks.](docs/guides/images/bridge-depth.png)

*Depth of the water almost three minutes into a flood. The valley and the flood are invented. The [first study guide](docs/guides/first-study.md) shows how to get this map.*

## What you can do with it

You describe a place and a flood in a **study**: the ground, the water that enters and leaves, and how long to follow it.
HydroFlow divides the ground into small squares, called cells. It calculates the depth and speed of the water in each one, over time.

There are three ways to work. They share the same studies, and the same study gives the same results in each:

- **Studio** shows maps and curves in your browser, in English or in French.
- **The command line** has the widest choice of operations and exports. It draws no maps or curves.
- **An assistant** can prepare, run and compare studies for you. It is a software agent, a program that follows instructions to perform a task. It connects through MCP, a shared way for software agents to use tools.

Your own programs can also use the [local HTTP service](docs/contracts/http.md).

| You want to | Studio | Command line | Assistant |
|---|---|---|---|
| Import ground heights from a file, in French coordinates for now | Yes, into the study | Yes, into the study | Yes, into the study |
| Describe rivers, water levels and the roughness of the ground | By answering questions, for one river | By answering questions, or in the study file | By answering questions, or in the study file |
| Add dykes, weirs, gates and bridges | In the study file | In the study file | In the study file |
| Use smaller cells in places you choose | In the study file | In the study file | In the study file |
| Estimate the time needed, run, and stop a run | Yes | Yes | Yes |
| See depth and speed on a map, at each saved time | Yes | Exports the values | No |
| Follow depth and speed at one place | As a curve, anywhere | As a table, at places named in the study | Prepares the same table, which you download |
| Get the greatest depth, first arrival and duration at a place | At the places named in **New study** | Yes | Yes |
| Export maps of these values for mapping software such as QGIS | No | Yes | No |
| Copy a study, change it and compare the two results | Yes | Yes | Yes |
| Run a series of studies | No | Yes | Yes |

"In the study file" means that no screen or form exists yet: you, or the assistant, write that part as text.
Each run keeps its study, its results and its warnings together, so that you can check or repeat it later.

![Curves of water depth and speed at the bridge, rising then falling.](docs/guides/images/bridge-curve.png)

*Depth and speed at one place during the same invented flood, as Studio shows them.*

## What not to expect

- **Not proven on a real flood.** HydroFlow is checked against known solutions and laboratory measurements, and some checks fail. No hydraulic engineer has reviewed it.
- **The greatest depths can be too high** where a steep wave hits a wall or meets slow water. Smaller cells do not correct this.
- **Results can change with the size of the cells.** Compare two sizes before you rely on a value.
- **Smaller cells and dykes, weirs, gates or bridges cannot be used in the same study.**
- **No 3D.** Each cell has one depth and one average speed. Rain, pipes and ground that erodes are not calculated.

Read the [known limits](docs/science/limits.md) before you use a result.

## Try it

You need Linux, Git, a C compiler and [Rust](https://rustup.rs), the language HydroFlow is written in. The first build downloads what it needs.

```sh
git clone https://github.com/Improba/hydroflow.git
cd hydroflow
cargo build --locked --profile ci --workspace --bins
target/ci/hydroflow --root .work/runs run crates/hydroflow-model/examples/channel.json
```

The last command follows one minute of water in a small invented channel. It prints a line that starts with `run_id=`, then a long record of the run.
Put what follows the equals sign in place of `RUN_ID` to read the result at a place, given by its coordinates:

```sh
target/ci/hydroflow --root .work/runs at RUN_ID 700012 6600007
```

You should see a greatest depth of 0.444 m, reached after 7.3 seconds.

To see the run in Studio, install [Node.js 24](https://nodejs.org), then run these commands and open the address that the last one prints:

```sh
npm --prefix front ci --ignore-scripts --no-audit --no-fund
npm --prefix front run build
target/ci/hydroflow-server --root .work/runs --port 0 --studio-dir front/dist
```

Choose **Run history**, then your run. Press Ctrl+C in the terminal to stop Studio.

This channel uses the newest calculation, the one to choose for your studies. **New study** in Studio uses it too. The examples there still use an earlier one.

## Where to go next

| You want to | Read |
|---|---|
| Run a flood, change it and compare | [First study](docs/guides/first-study.md) |
| Work in the browser | [Studio guide](docs/guides/run-list.md) |
| Use every command | [Command line guide](docs/guides/cli.md) |
| Connect an assistant | [Assistant tools](docs/contracts/mcp.md) |
| Know how far to trust a result | [Known limits](docs/science/limits.md) and [how the water is calculated](docs/science/models/staggered.md) |
| See what exists and what is planned | [Product reference](docs/PRODUCT.md) |
| Find anything else | [Documentation index](docs/README.md) |

## Status, licence and contributions

HydroFlow is in development, and its name may change. Files and commands may change too.
The code is public, but no licence to use, change or share it has been granted.
To work on the project, start with the [contributor guide](AGENTS.md).
