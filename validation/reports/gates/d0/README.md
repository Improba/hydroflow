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

## Reference machine replay

The first clean checkout of `0d410e8` failed the existing
`cdpath_et_chemin_d_appel_sans_effet` assertion on the validation script's
help prefix. The script restored the expected prefix at `14c4962`. The same
test passed on the next checkout. No threshold or test was changed.

On the Linux reference machine, a second `git clone --no-local --single-branch`
into `.work/gate-clone` at `14c49621cc13a0830dbc8abdb8e8160be8027d44`
started without frontend dependencies, run archives or source edits.
The local retry reused Cargo's target cache from the initial check. No
project data, frontend packages or study outputs were copied. The local
limit factor was six for workstation contention. GitHub enforces its own
unscaled budgets. From the clone root, run the following in sequence.

```sh
CARGO_BUILD_JOBS=4 CI_BUDGET_FACTOR=6 npm_config_offline=true scripts/ci.sh
CARGO_BUILD_JOBS=4 scripts/validate.sh logiciel
```

All groups passed with 313 Rust tests, 84 controls and eight frontend tests.
The smoke profile reported 19 cases waiting for the engine. A waiting
case never counts as a successful hydraulic check.

```text
Step               Duration   Budget   Result
Format               348 ms     30 s   OK
Length               519 ms     30 s   OK
Documentation       5642 ms     60 s   OK
Secrets              242 ms     30 s   OK
NpmPolicy            238 ms     30 s   OK
Controls           46503 ms    150 s   OK
Policy             10781 ms    210 s   OK
Rejections          8624 ms     60 s   OK
Rustfmt             2274 ms     60 s   OK
Clippy             19680 ms   1680 s   OK
Tests              90123 ms   1680 s   OK
Corpus              3789 ms    180 s   OK
Smoke              10312 ms    180 s   OK
Install            10593 ms    330 s   OK
Bindings            4814 ms     60 s   OK
Typecheck          10468 ms    150 s   OK
Lint                5723 ms     90 s   OK
Unit                1690 ms     60 s   OK
```

The [clean software replay](clean-replay.md) passed, including the six
Git isolation tests, both live Docker controls and the independent archive
comparison. Both study digests and all 13 pairs of field hashes agree with
the [earlier run](logiciel.md). Engine provenance is specific to each build.
