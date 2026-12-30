# Slurm batch v1

Prepare a batch from a validated [campaign](campaign.md). Use the Linux
x86-64 static musl builds of `hydroflow` and `hydroflow-runner` from the
same revision and compiler. Install both executables in one directory
before preparing the batch. The output path must be new and its parent
must exist.

```sh
hydroflow campaign slurm prepare inputs/campaign.json batch
hydroflow campaign slurm verify batch
```

Preparation stages and verifies the campaign inputs, installs copies of
the executable pair and publishes the batch directory atomically.
Preparation and verification print the task map as JSON. Both commands
work offline.

| Path | Contents |
|---|---|
| `campaign.json` | Exact campaign file bytes |
| `studies/<id>/source.json` | Exact source study bytes for each entry |
| `studies/<id>/study.resolved.json` | Resolved study bytes in the [run directory format](run-directory.md) |
| `bin/hydroflow`, `bin/hydroflow-runner` | Executable pair |
| `array.sh` | Executable Slurm array script |
| `tasks.json` | Ordered array task map |
| `inventory.json` | Exact-byte payload inventory |
| `runs/<run-id>/` | Run archive published by an offline task |
| `submission/job.json` | Local scheduler association created on submission |
| `submission/runs/<run-id>/` | Run archive published by the associated Slurm task |

The payload inventory contains `schema_version: 1` and a `files` array
ordered by relative path. Each entry contains `path`, `size_bytes` and
lowercase hex `sha256`. The inventoried files are the campaign, both
study copies for each entry, both executables, the script and the task map.
The inventory and run outputs sit outside that payload. Verification checks
the exact payload paths, sizes and digests, requires executable modes for
the script and binaries, and rejects symbolic links within the payload.
It also derives the task map and script from the staged inputs and checks
the resolved bytes of each study. Protect the whole batch against
replacement by an untrusted party.

## Task map and resources

The task map has `schema_version: 1`, `max_parallel`, `cpus_per_task`,
`time_limit_minutes` and a `tasks` array. The array follows campaign order
and has one object per entry. Each object records the zero-based `index`,
campaign entry `id`, bound `run_id`, relative resolved `study` path,
`resolved_study_sha256`, `threads` and `max_runtime_ms`. An unbounded
study has a `null` runtime limit.

The run ID takes the form `batch-<digest-prefix>-<index>`. The prefix is
the first 32 lowercase hex characters of SHA-256 over the campaign file
bytes followed by each resolved study digest as 64 ASCII hex characters
in order. The index is decimal. These IDs and the script are deterministic
for the same inputs. A task launches a fresh study under its bound ID.
A duplicate launch under an active or published ID reports a conflict.

The script requests `--array=0-<last>%<max_parallel>` and the largest
thread count as `--cpus-per-task`. With a finite runtime limit on every
study, it requests the largest limit rounded up to whole minutes plus
one minute for worker startup and archive publication. If any study has
an unbounded runtime, the map has `time_limit_minutes: null` and the
array uses the site's time limit. Each worker uses the individual study's
thread count and runtime limit. The site must support the requested array
size, concurrency, CPUs and time.

## Relocation and task execution

Before submission, move or copy the batch as a directory and preserve its
executable modes. Submission sets the absolute batch directory as the Slurm
working directory. Slurm can spool the script to a separate path. The script
reads `SLURM_ARRAY_TASK_ID` and launches the staged CLI from the batch working
directory.

For an offline check, run the script from inside the batch directory with
`SLURM_ARRAY_TASK_ID=0 ./array.sh`. The equivalent CLI action is
`hydroflow campaign slurm task batch 0`. It verifies the batch before
starting a worker and prints the normal terminal run manifest. It uses
the staged runner and the same [run archive and replay contract](run-directory.md).
Use a writable batch owned by the account running the job.

## Submission and monitoring

```sh
hydroflow campaign slurm submit batch
hydroflow campaign slurm status batch
hydroflow campaign slurm collect batch collected
```

These commands use `sbatch` and `scontrol` from the local Slurm client and
require an authenticated connection to the same controller. Keep the batch
at the recorded absolute path, visible and writable on the compute nodes.
The CLI checks the batch payload before contacting Slurm. Monitor and collect
while the controller still retains the job records. An unavailable or
ambiguous record is an error.

Submission returns JSON with `schema_version`, numeric `job_id`, unique
`job_name`, `batch_directory`, `payload_sha256` and the ordered `tasks`
from the map. The record binds the verified inventory bytes and task map at
that absolute path to the returned Slurm ID and unique job name. The batch
accepts one submission attempt. Each submission starts on hold so the CLI
can publish its association before Slurm launches the tasks. By default
the CLI releases it once recorded. If submission or recording is interrupted,
use the job name in `submission/attempt.json` to locate any held job in Slurm.
Use a freshly prepared batch for a new attempt.

To leave a separate job on hold and confirm cancellation, run:

```sh
hydroflow campaign slurm prepare inputs/campaign.json held-batch
hydroflow campaign slurm submit held-batch --hold
hydroflow campaign slurm cancel held-batch
```

Status and cancellation return the numeric `job_id` and an ordered `tasks`
array. Each row has `index`, `id`, `run_id` and the controller's `state`.
Cancellation verifies the recorded array identity before calling `scancel`
and waits for the tasks to reach terminal states. Terminal tasks keep their
observed states, so check the rows for `CANCELLED`.

## Collection and replay

The destination is a directory outside the batch. Its parent must exist.
Collection returns the status report with three additional fields per task:

| Field | Meaning |
|---|---|
| `collection` | `verified`, `missing`, `invalid`, `pending`, `cancelled` or `failed` |
| `archive` | Absolute path to a verified copy, or `null` |
| `error` | Verification or publication error, or `null` |

A scheduler task must be `COMPLETED` to qualify for collection. The
normal run archive reader checks the manifest, artefact inventory and
digests. The CLI then checks the completed archive's run ID, resolved
study digest, thread allocation and configured runtime limit against
the mapped task. It verifies the staged copy before atomically publishing
it as `DESTINATION/<run-id>/`. Existing archives are accepted only if they
match the verified source and are never replaced. Each archive is published
independently. The command exits with status 1 if any task lacks a verified
copy and reports the verified siblings in the same JSON output. Use a
collected archive's `study.resolved.json` to replay it with the same build.

The complete workflow targets a single locally configured controller.
The real cluster trial is outstanding.
