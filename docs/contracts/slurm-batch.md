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
| `runs/<run-id>/` | Verified run archive when the task publishes one |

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

Move or copy the batch as a directory and preserve its executable modes.
The explicit Slurm submission must set its working directory with
`sbatch --chdir=<absolute-batch-path> <absolute-batch-path>/array.sh`.
Slurm can spool the script to a separate path. It reads
`SLURM_ARRAY_TASK_ID` and launches the staged CLI from the batch working
directory.

For an offline check, run the script from inside the batch directory with
`SLURM_ARRAY_TASK_ID=0 ./array.sh`. The equivalent CLI action is
`hydroflow campaign slurm task batch 0`. It verifies the batch before
starting a worker and prints the normal terminal run manifest. It uses
the staged runner and the same [run archive and replay contract](run-directory.md).
Use a writable batch owned by the account running the job.

To collect a completed task, verify the batch and open the completed
archive with the normal run archive reader. Match the archive's run ID,
resolved study digest and configured resources to the task map. Store
submission identity and scheduler state outside the immutable payload.
