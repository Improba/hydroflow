# Rust workspace and data flow

## Current boundaries

The root `Cargo.toml` owns dependency resolution and the `ci` profile. Each
member disables publication. The committed root `Cargo.lock` pins build
inputs. Use [the test commands](../testing.md#checks-on-every-change) after
changing a member. The [D0 plan](../plans/d0.md) introduces production
components only when a work item needs them.

| Member | Role | Inputs and outputs |
|---|---|---|
| `hydroflow-model` | [Study and run contracts](../contracts/README.md), shared value types, errors and display name | Finite SI quantities, projected coordinates and datum compatibility |
| `hydroflow-engine` | [Synthetic test model](dummy.md) | Takes a validated study and emits borrowed field values, diagnostics and progress at step boundaries |
| `hydroflow-store` | [Immutable run directory](../contracts/run-directory.md) | Takes a validated study, field frames, events and samples, then publishes and checks a terminal run |
| `xtask` | Independent validation and dependency checks | Reads registered definitions and references, checks hashes and writes the matrix and profile reports |

One study uses one projected horizontal reference system. Coordinates are
easting then northing in metres. Callers must check that the EPSG code
describes the intended projection. Record the vertical datum separately.
Comparing elevations requires known, matching datums. Raster registration
and row direction are explicit. Durations use seconds, timestamps use UTC.
A display projection never determines the equations.

## Dependency rules

`cargo run --frozen -p xtask -- policy` resolves the locked Cargo graph
including build and development dependencies. The model depends
only on the approved
serialization and schema packages from crates.io. The engine can depend on
model types. A traversal from the engine rejects declared native linkage,
native build tools and recognized asynchronous, server and interface
packages through indirect edges and aliases. Check unfamiliar dependencies
in review too. Cargo metadata alone cannot detect undeclared native calls
or every asynchronous implementation.

The checker evaluates declared licence expressions against
[the allowlist](../../deny.toml). Unsupported expressions and missing
licences require review. The [project licence](../plans/decisions.md) is
reserved to the owner. The dependency policy grants no right to publish
the project.

## Execution path

The synchronous dummy engine calls a consumer supplied by the caller.
It does not own file paths, network listeners, clocks or worker processes.
The caller can request a stop between completed steps. Only the dummy
formula is available at this stage. The hydraulic engine follows in D1.

The archive writer depends on the model. The caller maps engine outputs to
storage inputs. This keeps filesystem and compression code outside the
engine. The local archive uses plain Zarr v3 chunks and a separate inventory
as tested by the [independent reader](../../validation/reports/gates/d0/interchange/README.md).

In the next D0 work items the command line, HTTP server and local MCP
adapter will call the same synchronous operations. Each operation will
validate a versioned study, resolve its inputs and launch a process in a
dedicated run directory. The process will write fields as binary arrays,
with their inventory and hashes in the archive. Run files will be
authoritative. The server index will be rebuildable. The Studio follows in D2.
