# Native cost at matched wave requirements

This [uniform comparison](../plans/adaptive-physics.md#uniform-cost-at-matched-requirements)
asks when replacing a full quintic by the fixed reduced column is
worthwhile. Reuse the [three packet experiments and separate regression](reduced-protocol.md)
without changing their definitions, gates or eligible passages. The
cubic also has two coefficients. The cheaper qualifying competitor can
depend on what the engineer requests.

## Freeze before timing

Pin the reviewed [Q12-R report](../../validation/reports/research/reduced-results.json),
the new solver, checker, driver and this protocol in Git. Use a clean
tree. Reproduce the prior report byte for byte, including the control
replays, eligibility, in-band sign checks and adverse result at κ = 6.
Use the same [Python environment](region-results.md#checks-and-reproduction)
with BLAS and OpenMP restricted to one thread. Record the machine,
compiler, command, executable digest and input digests before timing.

Build a single Rust 1.93.1 executable with the 2024 edition, `-O`
and one code generation unit. Use binary64 and the same physical-space
algorithm for all three spaces. Only the launch may use harmonics.
Run the [same staggered midpoint equations](region-protocol.md)
with the fixed [reduced subspace](reduced-column.md) or one of its two
controls on every face. Factor the time-independent operators once.
Use direct solves without iteration or stopping tolerances. Include
initialisation, all coefficients, the instantaneous acceleration
solve for bed pressure at every save and every output write.

The invocation takes the packet, geometry, column, literal `0` for
known zero shear, and a new path. Reject missing or unsupported shear
before any prediction. At time zero and every fourth step through the
last saved instant, write one little-endian binary64 row containing
time, then all cell elevations, all cell discharges and all endpoint
bed pressures, in order of increasing x. The requested fields, grid,
interval and duration are identical across columns for a given run.
This uniform trial has no patch transfers, error estimates or retries.

## Schedule and verification

Use logical CPU 1 on the reference Core Ultra 7 155H. Do not schedule
another campaign or compilation during timing. Use the same local
filesystem for all files. Record load, process CPU time, elapsed time,
peak RSS, work counts, payload size and digest for every invocation.
Measure monotonic wall time around the entire GNU time invocation
through successful exit with flushed and closed files. This includes
process start and page-cache writes. Durability on power loss is
outside the measurement. Build, external audit, hashing, independent
scores and report production are outside the timed interval.

Run lower, higher, crossing and original in that order, O before W.
For each pair of packet and geometry, warm once in cubic, quintic,
reduced order. Run five rounds, starting in this order and rotating
one place left each round. Retain the warm files. Delete only exact
repeat copies after checking their digests, byte counts and work.
Keep all receipts. Do not discard outliers or select another batch.

For all 24 trajectories require the archived Q12-R reference hashes,
complete finite native arrays, exact times, launch agreement, maximum
field and independent probe discrepancies at most `1e-10` in the
[original wave scales](reduced-protocol.md#checks-and-decision),
and identical signal decisions including failed gates. Exercise late
corruption away from the probes, altered pressure, incorrect time and
truncation. Verification failure, missing observations, interference
dominating the measurement or expiry of the two-day cap means abstain.
Never replace the timing of a failed trajectory with a successful one.

## Decision per request

Use the [U4 cost rule](patch-protocol.md#sentinels-timing-and-decision)
as a prospective threshold for a useful improvement. For each packet
a column qualifies only if the signal passes in **both** geometries.
Compare the reduced column with every other qualifying column for
that packet. Preserve timings for failed columns as descriptive data.

For each eligible comparison divide reduced elapsed time by comparator
elapsed time within each round. Require the median of those five
ratios to be at most 0.90 and the reduced column to be strictly faster
in at least four rounds. Require both geometries and all eligible
comparators. Report each packet separately. A miss on any of the
three primary packets rejects a general saving. Keep the original U4
packet as a separate regression. An advantage over the quintic alone
cannot displace a qualifying cubic without a separate win against it.

Do not infer production cost, accuracy on other spectra, a spatial
selection rule or a change to the rejected U4 result. U5 stays deferred.
