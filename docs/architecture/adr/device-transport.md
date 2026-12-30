# Optional accelerator for D1

**O9.** Select CUDA via cudarc 0.19.4 for a reversible D5-4 implementation
on the reference NVIDIA host. Use binary64 with multiply-add contraction
disabled, precise division and square root, and no flush-to-zero.
The [trial](../../../validation/reports/gates/d5/transport.md) rejects
binary32. Vulkan binary64 missed the planar basin. CubeCL adds an
unverified compiler path. Only the four paired CUDA controls have passed.

Keep the CPU default and the [dependency boundary](../overview.md#dependency-rules).
An optional external crate owns the driver, device memory and launch
checks. Require an explicit compatible device and record target, hardware,
precision and build options. Reject an unavailable request. Never select
a different backend silently or ship native libraries without approval.

Keep state resident, avoid dry work with a verified wet-front halo and
check actual end-to-end speed against the triggering study. Require all
17 frozen comparisons before delivery. Retain only one accelerator
kernel and update D1 first. Reconsider the choice on any failed gate.

[U4 failed](../../science/patch-trial.md#decision-on-30-december-2026).
Keep pressure workspace and signed vertical state replaceable. Do not
put layer counts in the public contract. This decision covers D1 only.
