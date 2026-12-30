# Plan

This page replaces the phase plans, gates and conventions as the working
instructions. Three steps, in order. The owner decides when a step is done.

## Goal

One hydraulics engineer outside the project looks at one HydroFlow study and
tells us whether it is useful.

## What exists

The local CLI, API, MCP and Studio prepare, run, read and compare 2D studies.
Analytical cases, conservation, restart and thread determinism are
[checked](../../validation/reports/gates/d1/evidence/README.md). No comparison with
a measured transient flood has been made. GPU runs work but whole studies
[remain faster on the CPU](../../validation/reports/gates/d5/observation.md).

## Steps

| | Step | Done when | Limit |
|---|---|---|---|
| 1 | The owner runs the bridge study in Studio, then changes one input and compares | The obstacles met are listed and the blocking ones fixed | One day |
| 2 | Compare HydroFlow with the 1959 [Malpasset observations](../data/malpasset.md), beside the [TELEMAC run already qualified](../architecture/adr/0011-code-tiers-oracle.md) | One table and one map show the error at every observed point, including the bad ones | Two days |
| 3 | Show the study to an external engineer | Their questions become the next plan | Owner's call |

**Step 2 inputs.** Run locally with the historical terrain kept outside Git.
Redistribution rights stay open under [X1](decisions.md) and concern any publication
or delivery. Confirm local use with the owner before starting. Choose a grid within
the current cell limit. Fix the error measures before the first run. Report the
known doubts about the observations beside the results.

## Stopped

Restart only on a request from the owner, for a need stated by a user.

| Work | Where it stands |
|---|---|
| [Unified physics](adaptive-physics.md) | No qualifying result. The [mixed trial](../science/mixed-results.md) met its accuracy checks and missed its cost limit |
| [Zoom, 1D and nesting](d3.md) | [Zoom missed its cost target](../architecture/adr/fixed-zoom.md) |
| GPU and distributed runs | [Closed](archive/d5.md#13-closeout) with the CPU recommended |
| [Local models](d4a.md), [3D](d4b.md), [installers and alpha](d6.md) | Wait for step 3 |
| Usability panels run by agents ([D2](d2.md)) | Replaced by step 1. Recover useful fixes from [PR 69](https://github.com/Improba/hydroflow/pull/69), then close it |

## Reference only

These documents explain past decisions. Do not follow them as instructions.
[Conventions](conventions.md), [launch guide](lancement.md), [decisions](decisions.md),
[progress tracker](etat.md) and the closed plans for [S0](archive/s0.md),
[R0](archive/r0.md), [R0 trials](archive/r0-essais.md), [R0 product](archive/r0-produit.md),
[D0](archive/d0.md), [D1](archive/d1.md) and [C1](archive/c1.md).
Reserved decisions (X) in the decisions file remain in force.
