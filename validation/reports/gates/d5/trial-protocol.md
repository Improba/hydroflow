# Transport and precision trial

Use the [frozen inputs and limits](agreement.md) from `5b5d2a1`.
Retain input hashes, the disposable source, its lock and executable
hashes, commands, failed attempts and timings outside Git. Limit O9 to
two days. Check toolchain fit for wgpu, CubeCL and CUDA via cudarc.
Start with wgpu on Vulkan because the [previous investigation](../../../../docs/architecture/adr/calcul-gpu.md)
reached the reference card in both precisions.

## Before measuring

Use the RTX 4070 Laptop GPU on the reference host. Pin the Rust 1.93.1
release build and low-priority processes to CPUs 0,1,3,6,8,10. Use one
CPU worker for the small controls and six for the two 240,000-cell
studies. Run one timed process at a time. Verify CPU output against the
frozen references. Separate setup, host work, transfers, dispatch and
field output where observable. Disclose overlaps and any missing timing.
The shared display, cache state and clock changes preclude a precise
hardware ranking.

## Comparison

1. Check both device precisions on a small case before the full sweep.
   Compare each of the 17 inputs in CPU binary64, then in both device
   precisions. Alternate device order between cases. Retain refusals,
   timeouts and missing results. Stop an individual run at 1,800 seconds.
   Repeat the bridge in reverse order for timing variability.
2. Run the transport update on device. Keep bed differencing, boundary
   fluxes, step selection and friction on the CPU in binary64. Read back
   every update. Single precision here describes the device arithmetic
   only. Record the elevated lake separately. A failed gate excludes that
   path from unqualified use even when the average error is small.
3. Compare elapsed times over matching solver and field-output scopes.
   A timestamp around dispatch alone cannot establish application
   speedup. This harness omits product archives and display. Use D5-4
   for a new comparison on the triggering example with a product backend.
4. Review the dependency boundary, duplicated numerical code and U2 to
   U4 evidence before deciding O9. Leave CAP-1, full valley and a second
   device open in the absence of measurements.
