# Plan

This page replaces the phase plans, gates and conventions as the working
instructions. The owner decides when a step is done.

## Goal

Decide whether one model can run plain shallow water over a valley and richer
physics where the flow needs it, then build it into the engine.

## What exists

The local CLI, API, MCP and Studio prepare, run, read and compare 2D studies.
Analytical cases, conservation, restart and thread determinism are
[checked](../../validation/reports/gates/d1/evidence/README.md) with first order. New studies use the
[staggered scheme](../science/models/staggered.md), which is experimental, with structures, fine
zones, rivers at the sides and maximum maps. The Malpasset observations
[cannot separate the models](../science/local-enrichment.md#malpasset). GPU runs work but whole studies
[remain faster on the CPU](../../validation/reports/gates/d5/observation.md).

## Steps

| | Step | Done when | Limit |
|---|---|---|---|
| 1 | [Prototype](../science/local-enrichment.md) of one state with local enrichment | Done on 30 December 2026. Smooth waves, 1D and 2D | |
| 2 | Break it. Dry fronts, breaking and friction, then a published flume experiment with a submerged bar | The error against measurements is known, or the failure is explained | Two days |
| 3 | Second-order fluxes in the engine | Done on 31 December 2026 as an [option](../architecture/adr/0015-optional-second-order.md). Exceptions are in the [sheet](../science/models/second-order.md#4-evidence) | |
| 4 | Local enrichment in the engine, off by default | Done on 31 December 2026. Runs, resumes and threads from a study file | |
| 5 | Compare with the 1959 [Malpasset observations](../data/malpasset.md), with and without enrichment | Done on 31 December 2026. The observations [cannot separate the models](../science/local-enrichment.md#malpasset) | |

**Now, by decision of the owner on 2 January 2027.** Move to [one calculation](../architecture/adr/0016-one-calculation.md).
Its conditions set what must be true before an earlier scheme stops running. Studio work is open
again for one path: create a study, run it and read its results, with the same path through MCP.

Step 2 decides whether 3 and 4 go ahead. Step 5 needs only the existing engine and
can start as soon as the terrain is available. Keep the historical terrain outside
Git. Its redistribution rights stay open under [X1](decisions.md).

## Stopped

Restart only on a request from the owner.

| Work | Where it stands |
|---|---|
| [Earlier unified physics trials](adaptive-physics.md) | Useful theory. Their [cost comparison](../science/mixed-results.md) left little room for a gain |
| [Zoom, 1D and nesting](d3.md) | [Zoom missed its cost target](../architecture/adr/fixed-zoom.md) |
| GPU and distributed runs | [Closed](archive/d5.md#13-closeout) with the CPU recommended |
| [Local models](d4a.md), [3D](d4b.md), [installers and alpha](d6.md) | Wait for step 4 |
| Other Studio work and usability panels ([D2](d2.md)) | Paused by the owner. [PR 69](https://github.com/Improba/hydroflow/pull/69) stays parked |

## Reference only

These documents explain past decisions. Do not follow them as instructions.
[Conventions](conventions.md), [launch guide](lancement.md), [decisions](decisions.md),
[progress tracker](etat.md) and the closed plans for [S0](archive/s0.md),
[R0](archive/r0.md), [R0 trials](archive/r0-essais.md), [R0 product](archive/r0-produit.md),
[D0](archive/d0.md), [D1](archive/d1.md) and [C1](archive/c1.md).
Reserved decisions (X) in the decisions file remain in force.
