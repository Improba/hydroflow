# Bounded trial of lossless observation transfer

The complete [product comparison](execution.md) was slower on CUDA.
The execution lead has at most two days for one reversible trial before
the scaling review. The CPU and existing dense GPU observer remain
the controls. No mesh, physics, sampling or precision change.

## Candidate

Transfer only rows with at least one nonzero bit among the three
binary64 values. Never discard signed zero, a small positive depth,
a dry-cell discharge or an invalid state. Restore original row indices
and clear previously active rows. Preserve the observer call at every
accepted step, including steps between frames. Keep the dense path
available in the separate validation build. Record the additional
buffer budget and synchronization costs. Avoid a new toolchain.

## Rejection rules

- Check sparse and dense inputs, an incomplete final block, an empty
  state, a wet front that retreats, index bounds and signed zero. Compare
  reconstructed fields bit for bit with dense downloads. Include a
  deliberate fault to prove that a mismatch is detected. Do not select
  the candidate on the basis of how fast an invalid run fails.
- Measure one complete gorge replay before investing in full integration.
  Compare fields, diagnostics, peak maps and warnings with the dense GPU
  result. A slower candidate than the faster of the two measured dense
  CUDA runs stops the trial. A quicker one only merits further testing.
- If retained, require the [17 frozen comparisons](agreement.md) and
  [complete product controls](execution-protocol.md), including repeat
  pairs in both orders. Require equivalent GPU outputs to the dense
  path and keep every CPU tolerance. Report any added memory and costs
  on a fully wet case. Keep correctness and runtime verdicts separate.
- Claim an improvement over CPU only if CUDA is faster in both timed
  pairs on this laptop. Report the 60 s example budget independently.
  A failed trial preserves the default CPU path and the negative finding.
  Revisit remaining limits at the scaling review. Do not extrapolate to
  larger domains, vertical refinement or distributed execution.
