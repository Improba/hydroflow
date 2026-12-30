# Follow-up decision rule

On the frozen matrix, Vulkan f32 failed A03 and both L02 trajectories.
Vulkan f64 failed L02 planar. Retain the full reports regardless of any
subsequent result. Before running any CUDA experiment, fix this narrower
comparison on the same host, geometry, CFL and archive code.

Use NVRTC 12.8.93, cudarc 0.19.4, binary64 and compute_89. Request precise
division and square root with no flush-to-zero. Switch only the compiler's
multiply-add contraction setting within each CUDA pair. Retain identical
kernel source, binary and inputs, comparing to the same frozen CPU archive.
Run A02, A03, L02 planar, L02 radial in this order. Before each pair
require CPU acceptance. Start with contraction disabled on A02 and L02
planar. Reverse the order for A03 and L02 radial. One attempt per setting
and input, stop after 1,800 s per attempt. A setup or instrumentation error
requires a new run directory and an explicit reason. A numerical failure
is a result. Compare all accepted steps or requested saves as in D5-2.
Record successful launch counts, CUDA event durations and wall time.
No timing rank or cross-compiler attribution follows.

Only advance a setting to D5-4 if all four diagnostics pass. Prefer the
uncontracted setting on a tie to match D1's expression ordering. If neither
qualifies, leave backend delivery blocked and assess first divergence.
Any selection requires a new 17-case production comparison. Do not waive
any mismatch or make the CUDA toolkit a dependency of the CPU engine.
