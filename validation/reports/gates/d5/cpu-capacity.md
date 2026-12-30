# CPU study limits on the reference laptop

The [eight offline checks](cpu-capacity.json) locate two independent
obstacles to running the full valley through the application. Neither
establishes that a machine is out of memory.

1. The 10 m valley terrain request falls outside the registered IGN
   LiDAR HD coverage. The CLI refused it before creating a cache.
2. With a supplied flat study at the same dimensions, validation refused
   the 960,000-cell grid before creating an archive. This is a geometry
   check only. The [direct valley experiment](../d1/evidence/site.md)
   used a different execution path.

## Limits observed

The production CLI and worker at `24a2809` completed a synthetic one-second
lake on 600 by 400 cells with one worker in binary64. Both saved states
passed the equilibrium check and the archive was readable through the CLI.
The smallest excess, 2,243 by 107 cells (240,001), and the next row at
600 columns were refused. A supplied million-cell study failed at the same
stage. No runtime can be assigned to these refused requests.

A 400-cell schedule passed validation at 60,000 intervals and failed at
60,001. No archive was requested for either schedule. Validation alone
cannot establish that the larger output would fit.

## Input and output costs

For N cells the four inline arrays need at least 8N − 4 bytes for
digits and separators alone. The decoded samples occupy 32N bytes.
The three uncompressed binary64 fields occupy 24N bytes per frame.
The [size calculations](cpu-capacity.json) include 61 frames for the
valley and an illustrative 97 frames for each 24-hour CAP-1 request.
They exclude the solver working set, additional diagnostics, packaging,
compression and filesystem overhead. The 10-million and 100-million
figures are arithmetic bounds only. No device or distributed runtime
has been measured by this diagnostic.

Preserve both safeguards. A separate capacity trial must review the
terrain footprint, input size, working memory, disk space and output
limits together before raising either cap. Repeat the affected comparisons
after a reviewed correction, as required by the [capacity rule](../../../../docs/plans/archive/d5.md#capacity-branch-of-d5-1).

## Reproduce

From a clean checkout at the recorded revision on Linux, with locked
dependencies available offline, use a fresh destination.

```sh
cargo build --offline --locked --release -p hydroflow-cli -p hydroflow-app
mkdir -p .work
python3 -B scripts/research/check_capacity.py --cli target/release/hydroflow --output .work/limits
```

Compare outcomes and saved field checks. Run identifiers vary between
invocations. The script records binary digests and the source revision.
