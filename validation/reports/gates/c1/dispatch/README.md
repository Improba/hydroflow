# Submitting and verifying a Slurm array

This [software profile](../../../logiciel.md) check exercises the actual CLI
and an isolated Slurm node. The [single-job probe](../scheduler/README.md)
describes the pinned environment and local resolver. Both new reports
identify the source commit, executable hashes, input snapshots, array
indices, job state, verification controls, resource limits and cleanup.

| Replay | Tasks | Array wall time | Workflow wall time |
|---|---:|---:|---:|
| [Required workflow](report.json) | 2 | 6.779 s | 10.077 s |
| [Extended run](extended.json) | 12 | 35.229 s | 41.788 s |

These times exclude the clean static build. The extended run used the
pre-rebase commit. Both revisions have Git tree
`4c1bbefd653103f52115b5372604d863137e9cd5`. To rebuild either source use
the retained workflow commit `edde2ede0878eddb04e4787ee76c38000d52e498`. A rebuilt executable
includes that commit ID, so compare the archived fields rather than
expecting the two executable digests to match.

The small array varies Manning roughness over four simulated seconds.
A one-CPU node with a 768 MiB container limit ran one task at a time.
Each task requested one CPU and two minutes of scheduler time. A separate
held array was cancelled and its terminal states checked. A changed input
blocked submission. A missing result and a modified archive both blocked
verification of the affected entry while preserving successful siblings.
The workflow removed the original run directories and replayed the study
from the verified collection. All 13 field hashes matched.

The verifier rejects an unknown task state. This control initially exposed
a permissive status reader. The [offline tests](../../../../../crates/hydroflow-cli/tests/slurm_batch/dispatch.rs)
cover the correction. The [profile checks](../../../../../scripts/software/test_scheduler_report.py)
also reject absent, duplicate, stale and unsuccessful scheduler reports.

## Reproduction

Prepare the images and locked Cargo cache as in the
[probe](../scheduler/README.md). From a clean checkout run
`scripts/validate.sh logiciel` and, separately,
`python3 -B scripts/software/slurm_trial.py --extended`. Both run without
network access inside the scheduler. Retain the printed report and logs.
Each run removes its own container, state volume and scratch directory.
The shared image remains available through the C1 gate.

Real cluster trial status is `not run`. The results cover neither site
authentication nor distributed storage or multi-node scaling.
