# 0004. Project labels

**Status** Accepted

Mark every resource created outside Git as belonging to the project. Use `.work/`
in the primary clone as the temporary root. Locate that clone through the common Git directory.

- Under this root, use `worktrees/<id>/` for branch `lot/<id>` or `feat/lot/<id>`
  and `lots/<id>/` for disposable files. IDs may contain letters, digits, hyphens and
  underscores. Keep any branch whose merge status is uncertain.
- Start processes with `HYDROFLOW_LOT=<id>`. At launch, record field 22 of
  `/proc/<pid>/stat` in `pids/<id>/<pid>`. Verify ownership, identity and the project
  label before requesting termination through a Linux process file descriptor.
- Reserve `build/<id>/` for builds and `expired/<id>/` for obsolete logs and reports.
  Keep evidence, shared caches and work in progress outside these directories.
- For a disposable prototype, pass `phase --prototype <topic>`. Only
  `conception/essais/<topic>/` alongside the primary clone qualifies. Git must ignore
  the directory and its `.hydroflow` file must contain `project=hydroflow`.
- Label Docker resources with `project=hydroflow` and containers with `lot=<id>` as well.
  Prefix Compose project names with `hydroflow-`.
- Reserve local builder `hydroflow-builder` (driver `docker-container`, node
  `hydroflow-builder0`). Pre-create local volume `buildx_buildkit_hydroflow-builder0_state`
  without driver options and with labels `project=hydroflow` and `builder=hydroflow-builder`.
  Clear the cache only on this active builder after verifying its dedicated volume.
  Never run a global cleanup.

See [commands and controls](../../testing.md#cleanup).
