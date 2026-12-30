# C1 single-node Slurm probe

The [machine report](report.json) records the source commit, Cargo lock digest,
static x86-64 musl binaries, pinned Debian base, local image ID, fixture
digests, job result and cleanup identities. The [Slurm recipe](../../../../../scripts/software/slurm/Dockerfile)
pins Slurm 22.05.8 and MUNGE packages.

## Result

The [probe](../../../../../scripts/software/slurm_trial.py) built the
production CLI and its companion runner from the same commit with locked,
cached dependencies. The ELF check accepted both binaries and rejected
a dynamically linked control. The fixture adapts the frozen
[A03 input](../../../../cases/a03-conservation-volume/case.toml) to four
seconds of simulated time in the public study format.

Slurm reported `COMPLETED` with exit code `0:0`. The job reported UID
`10001` and only the loopback interface. The CLI rejected a zero-duration
study, verified the completed archive with `inspect`, and detected the
changed `events.jsonl` in a copied archive.

The result covers one short synthetic hydraulic run on one node with one
allocated thread. The scheduler uses a container-local MUNGE key, process
tree tracking and a loopback resolver for Docker network mode `none`.
Docker caps the container at one CPU and 768 MiB. Slurm's memory request
is a scheduling reservation in this configuration. Site authentication,
storage, modules and accounting require site-specific qualification.
The real cluster trial status is `not run`. The full array, cancellation,
collection and replay are part of [C1-4](../../../../../docs/plans/c1.md#c1-4-submit-monitor-cancel-collect-and-replay).

## Reproduce and update the report

From a clean checkout of the revision to verify, use Python 3.11 or newer,
GNU `readelf`, the Cargo registry cache and a local Linux x86-64 Docker
daemon. The first image setup may fetch the pinned base images and Debian
packages. The Cargo build and Slurm job run offline.

```sh
python3 -B scripts/software/slurm_trial.py --probe
```

On success, the command prints the absolute path to the new `report.json`
under `.work/evidence/<lot>/`. Confirm that `passed` is `true` and that
`commit` matches `git rev-parse HEAD`. Copy the generated file byte for
byte to [report.json](report.json). Keep the source commit recorded by the
probe when committing the evidence separately. The lot directory also
holds the build and package logs, scheduler and job logs, both rejection
logs, cleanup previews and the finished archive under `archives/<run_id>/`.

## Earlier trials

| Trial | Observation | Disposition |
|---|---|---|
| Initial image setup | The default cgroup v2 plugin required systemd. The installed Slurm version rejected `CgroupPlugin=disabled`. Address resolution also failed on the loopback-only network. | Selected the available cgroup v1 plugin for the container, used process-tree tracking and scoped the resolver change to local addresses. |
| `703346a` | Slurm reached idle. The CLI rejected the study because the public SWE format requires north-first rows. | Reversed the exported A03 rows for the public study while preserving the geometry and values. |
| `dda9738` | The job and archive verification passed. The phase preview included the intended foreign control because Docker inherited the image's project label. | Assigned the control its own project label and repeated the real job and both cleanup checks. |

The failed program reports and logs are retained outside Git in
`.hydroflow-evidence/slurm/` beside the shared checkout, under
`scheduler-583fd71ff817/` and `scheduler-a829a317969c/`. The stopped setup rehearsal
`scheduler-6d6d6817adbe` produced no scheduler result. Its scratch files
were removed, and the subsequent probes used worktree-local scratch.
The abandoned draft image, state volumes and internal network were
removed by checking their exact identities and ownership labels.

## Cleanup

The lot preview and apply ran in an isolated Git repository with Git
transport disabled. Cleanup removed the scheduler container and lot
scratch directory. The foreign control survived lot cleanup and the
harness retired it afterward. The phase preview listed the labelled
scheduler container, image, state volume and internal network. It skipped
the pinned TELEMAC reference image and excluded the foreign control.

The successful probe's image, state volume and detached internal network
remain available for C1 and are identified in the [report](report.json).
After the C1 replays, coordinate their removal with D2 using the
[phase cleanup procedure](../../../../../docs/plans/c1.md#12-phase-cleanup).
