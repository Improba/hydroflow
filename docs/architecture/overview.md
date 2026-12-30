# Rust workspace and data flow

## Current boundaries

The root `Cargo.toml` owns dependency resolution and the `ci` profile. Each
member disables publication. The committed root `Cargo.lock` pins build
inputs. Use [the test commands](../testing.md#checks-on-every-change) after
changing a member. The [D0 plan](../plans/archive/d0.md) introduces production
components only when a work item needs them.

| Member | Role | Inputs and outputs |
|---|---|---|
| `hydroflow-model` | [Study and run contracts](../contracts/README.md), shared value types, errors and display name | Finite SI quantities, projected coordinates and datum compatibility |
| `hydroflow-engine` | [Hydraulics](../science/models/shallow-water-2d.md) and [synthetic tests](dummy.md) | Takes a validated study and emits borrowed field values, diagnostics and progress at step boundaries |
| `hydroflow-store` | [Immutable run directory](../contracts/run-directory.md) | Takes a validated study, field frames, events and samples, then publishes and checks a terminal run |
| `hydroflow-app` | [Shared operations and worker](execution.md) | Validates and compares studies, launches and monitors one process per run, and connects engine events to the store |
| `hydroflow-cli` | [Command line](../guides/cli.md) | Reads study files, starts a local worker and returns machine-readable results |
| `hydroflow-server` | [Loopback HTTP API](../contracts/http.md) | Dispatches operations outside async workers, serves SSE and binary chunks, and reconciles a local index |
| `hydroflow-mcp` | [Agent tools](../contracts/mcp.md) | Uses the shared operation registry from standard I/O or the local HTTP service |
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
native build tools and recognized GPU, asynchronous, server and interface
packages through indirect edges and aliases. Check unfamiliar dependencies
in review too.

An optional accelerator must sit outside the default CPU build. It may
consume the engine's synchronous interfaces. The engine cannot depend on
the accelerator, even through a target-specific or optional edge.
The [policy](../../xtask/src/policy.rs) checks the resolved names of
`hydroflow-gpu`, wgpu, cudarc, CubeCL, Vulkan and ash families even
without Cargo's `links` marker. The [fixtures](../../xtask/tests/policy.rs)
exercise both dependency directions. Keep device buffers and precision
selection out of the study's physical state. The [transport trial](../../validation/reports/gates/d5/trial-protocol.md)
uses a disposable workspace. It adds no GPU dependency to the root lock.

The [resident CUDA backend](../../accelerators/cuda/Cargo.toml) has
a separate lock and an empty default feature set. The [offline check](../../scripts/check_accelerator.py)
pins the manifest and lock, matches registry digests against the root graph
and checks the separately reviewed bytemuck release under MIT. Dependency
edits require a fresh all-feature metadata review. No GPU toolchain runs
in hosted CI. The [direct driver](adr/device-transport.md) keeps the
native symbols private to the optional Linux build. Enable `cuda` only
on the reference host for the [comparison](../../validation/reports/gates/d5/driver.md).
D1 provides the physical clock, edge reconstruction and ordered balance
updates. The backend owns the resident grid, dispatch, failure checks
and selective downloads. Run records can distinguish CPU and CUDA
execution without changing the physical study. CPU workers refuse
queued GPU work. The [optional companion](../guides/cuda.md) enables
the `runner` feature and links the application observer into the separate
binary. CLI and HTTP launches default to CPU. A CUDA request probes the
installed companion before queueing. The worker checks its opened device
and build again before stepping. Resume follows the parent target.
Both paths feed every accepted state to the observer for maxima,
warnings, interruption and checkpoint publication. The CUDA companion
[transfers indexed rows](../../validation/reports/gates/d5/observation.md)
and reconstructs the complete state on the host. A step that only
advances the dry clock can reuse the previous observed fields.

The pinned crates.io package `rayon-core` 1.13.0 uses `links` for a
single scheduler version. Its reviewed build script emits only a rebuild
instruction, with no native library. The checker verifies the package
name, version, source, marker and SHA-256 digests of both `Cargo.toml`
and `build.rs` before accepting that marker. A version change requires
review. All dependencies still undergo the full traversal and licence check.

Cargo metadata alone cannot detect undeclared native calls
or every asynchronous implementation.

The checker evaluates declared licence expressions against
[the allowlist](../../deny.toml). Unsupported expressions and missing
licences require review. The [project licence](../plans/decisions.md) is
reserved to the owner. The dependency policy grants no right to publish
the project.

## Execution path

The synchronous engine calls a consumer supplied by the caller.
It does not own file paths, network listeners, clocks or worker processes.
The caller can request a stop between completed steps. The [hydraulic worker](../contracts/resume.md)
also supports continuation from a verified checkpoint.

The archive writer depends on the model. The caller maps engine outputs to
storage inputs. This keeps filesystem and compression code outside the
engine. The local archive uses plain Zarr v3 chunks and a separate inventory
as tested by the [independent reader](../../validation/reports/gates/d0/interchange/README.md).

All entry points use the same synchronous application layer. The host
selects a trusted local root. A dedicated worker publishes each terminal
archive. The MCP adapter reuses a matching active or completed study for the same revision. The [browser list](../guides/run-list.md)
uses the generated HTTP contract to read those run summaries. The [Studio](../contracts/studio.md) also reads verified binary field slices
from the local service. React owns the controls and view state. Giro3D renders the map,
with a canvas fallback for Plan. View changes never select a different hydraulic model.

The [software profile](../testing.md#software-verification) executes the
CLI and server as separate processes. It verifies study and field bytes
from the archive without trusting either interface's digest alone. The
[recorded comparison](../../validation/reports/gates/d0/logiciel.md)
establishes single-threaded synthetic replay. The [CPU checks](../../validation/reports/gates/d1/threads/README.md)
test reproducibility across worker counts.
