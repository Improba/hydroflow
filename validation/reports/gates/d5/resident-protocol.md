# Resident device verification

Use [the reviewed CUDA choice](../../../../docs/architecture/adr/device-transport.md)
and [frozen comparisons](agreement.md) at `6242568`. Preserve D1
replay and raw receipts. This work item covers an optional backend.
Product CLI and API target selection follow in D5-5.

1. Keep the native crate in its own locked workspace. Build only on
   explicit request, without modifying the default D1 dependency tree.
   Use binary64 and the uncontracted arithmetic profile. Decline missing
   device support, unsupported boundaries or compilation failures.
2. Keep state on the GPU between requested samples. Preserve the CPU
   clock, open-boundary forcing and balance order. Bound transfers by
   required edge information, reductions and actual outputs. Check a
   wet front entering an initially dry region. Include residual films
   in dry-work tests and reject invalid arithmetic before observation.
3. Identify the exact executable, device, build options, target and
   precision in run evidence. Keep the layout out of physical inputs.
   Check refusal and CPU defaults before wider hardware tests.
4. Use the same input identities, times, six-core affinity and local
   priority as the [transport trial](trial-protocol.md). Verify CPU
   replay first. Run the entire standard and extended comparisons
   without relaxing any limit. Preserve failed attempts. A kernel fault
   or incomplete comparison cannot qualify.
5. For the gorge, compare identical CPU and device save schedules over
   the same solver and raw field output scope. Use six CPU workers.
   Keep setup separate. Run one untimed qualification then three timed
   pairs, alternating which path starts, CPU first in the first pair.
   Report every wall time and the median paired ratio. Allow 1,800 s
   per invocation. Run only one long test at once. Include host
   orchestration, final synchronization, transfers and field output.
   Keep CLI archive, diagnostics and capacity claims separate until
   integrated end-to-end testing.
