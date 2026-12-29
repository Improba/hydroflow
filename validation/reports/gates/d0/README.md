# Software foundation evidence

D0 tests synthetic data. There is no hydraulic accuracy claim.

| Evidence | What it checks |
|---|---|
| [Independent field readback](interchange/README.md) | Zarr interoperability and a missing-chunk control |
| [Agent clients](mcp/README.md) | Two SDK generations and eight sessions across both transports |
| [First study](usage/README.md) | Independent readers, clean builds and verification of archived files |
| [Software profile](logiciel.md) | Distinct CLI and HTTP runs, a changed parameter, replay and cleanup |

## GitHub timing

The [cold workflow](https://github.com/Improba/hydroflow/actions/runs/52616745101/attempts/1)
and [warm rerun](https://github.com/Improba/hydroflow/actions/runs/52616745101/attempts/2)
used `612f80765e89a7febaba956a73d6040a92a46a60` with all three jobs enabled.
Durations use GitHub's `completed_at` minus `started_at` for each job,
including setup and teardown. The jobs run in parallel. Both runs passed.

| Job | Cold (s) | Warm (s) | Warm target (s) |
|---|---:|---:|---:|
| hygiene | 36 | 41 | 60 |
| rust | 118 | 64 | 180 |
| front | 17 | 21 | 120 |

The first run missed both Rust caches. The second hit both after
[cache warming](https://github.com/Improba/hydroflow/actions/runs/52616745114).
Neither frontend job restores an npm cache. Only Rust has a cold exception,
up to 300 s as described in [testing](../../../../docs/testing.md#measured-budgets).
For independent verification, read the jobs for each attempt on 29 December 2026.

| Job | Attempt | Job ID | Start UTC | Finish UTC |
|---|---:|---:|---|---|
| hygiene | 1 | 162820620181 | 21:23:18 | 21:23:54 |
| rust | 1 | 162820619932 | 21:23:18 | 21:25:16 |
| front | 1 | 162820619615 | 21:23:19 | 21:23:36 |
| hygiene | 2 | 162822326985 | 21:26:16 | 21:26:57 |
| rust | 2 | 162822326485 | 21:26:14 | 21:27:18 |
| front | 2 | 162822326884 | 21:26:16 | 21:26:37 |
