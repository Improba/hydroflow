# Capacity of the supplied coastal study

This is the separate [D5 capacity trial](../../../../docs/plans/archive/d5.md#capacity-branch-of-d5-1).
Use the CPU application from `6242568`. Preserve every production limit.
The [D5-1 refusals](cpu-capacity.md) and [D1 direct run](../d1/evidence/site.md)
remain distinct. The supplied terrain uses the five pinned files of the
fictional [R0 release](../r0/reyran-vallee-mer.json). No new IGN coverage,
historical validation, GPU, Studio, CAP-1 or distribution claim follows.

## Decision rule

Test whether **only** changing the hydraulic cell and cell-interval caps
to 960,000 and 57,600,000 in a disposable local clone is sufficient.
Require refusal above each candidate bound before any run directory
appears. Require readable completed archives at both bounds and for a
fully wet case with spatially varying bed and nonzero initial discharge.
Retain payload errors as failures even if the integration completed.
Any failure blocks recommending that pair of limits alone. A pass would
still require a separate reviewed product change with resource guards.

## Procedure

1. Build locked release binaries and identify both revisions by source
   and executable hashes. Verify the only two changed constants in the
   scratch tree. Hash all requests before execution. Use the reference
   laptop, logical CPUs 0,1,3,6,8,10 at niceness 10, one trial at a time.
   Keep build and preparation costs separate. Require at least 12 GiB
   of available memory and 20 GiB of free scratch space before each run.
2. Confirm refusal of the supplied study on the shipped CLI. Replay a
   240,000-cell still lake at one second on both builds. Check the first
   excess row at 600 columns, and 61 intervals on the candidate grid.
3. Exercise all 61 output frames on a flat 600 by 1,600 lake. Separately
   run a one-second fully wet diagnostic stress case. Keep the existing
   maxima and checkpoint limits. Measure the input, archive, field and
   diagnostics sizes, and peak resident memory. Account for compressed
   and raw sizes separately. Reject missing or corrupted fields.
4. Check the actual coastal input for one simulated minute at one and
   six workers. Require identical output fields and diagnostics. Verify
   the initial depth against the pinned source in archive row order.
   Compare the two worker counts on identical physical sampling.
5. If the moving prefix and schedule checks pass, run two six-worker
   observations of the one-hour baseline with 60 s saves, retaining
   failures. Limit each CLI invocation to 1,800 s. Inspect archives and
   check repeatability. Compare complete wall times to the 180 s site
   budget separately. Do not extrapolate to another roughness, the full
   workflow or any supported product runtime.

Record the first failed stage. Stop on an unexpected admission, resource
shortfall or failed supported control. Archive all logs and request hashes
outside Git. Exclude scratch binaries from delivery.
