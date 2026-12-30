# D1 hydrostatic reference evidence

Agents ran the hydraulic profiles from an independent clean clone of
`4297c0238cfcffbda7e064dbfb86c78719c2c72f`. The [preflight](preflight.log)
verified the two Córdoba inputs offline, replayed the steady controls and
compared the unsteady observations with their frozen extracts. The calculation
uses only the steady workbook. The [scope review](scope.md) explains why
L05, L06, M02, M03 and M04 remain research and why a transient measurement
comparison is still missing. No physical setting or earlier threshold changed.

## What to inspect

| Evidence | Result |
|---|---|
| [Smoke](smoke.json) | All 19 ready cases passed |
| [Rapid](rapide.json) | All 24 ready cases passed. The [reversed reduction](reduction.json) still failed the identity check as intended |
| [Standard](standard.json) | All 29 ready cases passed. Two drafts were excluded |
| [Extended](etendu.json) | 29 passed, five drafts excluded. [M01](steady.md) ended with an execution error and no score |
| [Software](logiciel.md) | The same clean revision passed interface, replay and cleanup checks before the report update |
| [Final interface replay](interfaces.md) | CLI, API and MCP returned the same reviewed 2,061,043-byte report at `a05e3f4` |
| [Grid comparison](adaptive.md) | The depth estimator covered the observed errors with the proposed margin. A shared bias defeated it |
| [Reyran cost](site.md) | A full valley variant on prepared terrain exceeded three minutes before adding the product workflow |

The external verifier hashes the generated studies and the binary traces.
For every shared passing case the metrics and run records, excluding elapsed
processing times, agree between profiles. The 27 earlier standard results
also match the [D1 worker replay](../threads/standard.json).
The [three regression archives](../../../../references/regression/README.md)
come from that earlier build. R01 and R02 gave zero maximum differences
for depth and both discharges. They control drift against the same implementation.
They cannot confirm the adequacy of the physics.

## Independent checks

Before executing the registered cases, independent agents reproduced
the three original traces and provenance files, recovered the 168
scoring stations directly from workbook XML and checked the experiment
designs. The eight forcing stations are separate. A second calculation
from the analytical CSV files reproduced the A12 errors, decisions and
synthetic bias results. See the [model sheet](../../../../../docs/science/models/shallow-water-2d.md),
[known limits](../../../../../docs/science/limits.md) and
[review record](https://github.com/Improba/hydroflow/pull/46).
No hydraulic engineer has qualified these results for a site decision.

## Reproduction

Use the [local profile instructions](../../../../../docs/testing.md) and
the [basin inputs](../basins/README.md) at the measured revision. Use the
verified absolute `DATA_CACHE` path and a clean clone. Run the four
profiles in table order in release mode. For the standard run only, set
`HYDROFLOW_A12_OUTPUT=.work/pairs.json`. Copy the report and pairs to
a separate directory. Restore the original tracked standard report from
the measured revision before the extended run and verify a clean tree.
The [protocol](../../../../../docs/science/protocol.md) specifies how the
measurement program transfers complete fields across 10 s windows.

## Runner timing control

The [measurement log](../../../measurements.jsonl) also records a separate
single-sample trend check at `dcd1b48` after a test-fixture correction.
Compare the [wrapper](smoke-1.json), [direct executable](xtask-1.json)
and [adverse control](control-1.json). These samples ran alongside a
scientific profile and cannot establish standalone throughput. The
instrumented synthetic archive has a different workload from the site trial.
