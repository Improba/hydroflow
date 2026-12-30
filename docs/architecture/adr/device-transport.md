# Optional accelerator for D1

**O9, revised during D5-4.** Use the CUDA Driver API and NVRTC 12
directly on Linux x86_64. Retain the single [D1 kernel](../../../accelerators/cuda/src/step.cu).
Use binary64, precise division and square root, no flush-to-zero and
no multiply-add contraction. The [trial](../../../validation/reports/gates/d5/transport.md)
rejects binary32. Vulkan binary64 missed the planar basin.

The [first resident run](../../../validation/reports/gates/d5/resident.md)
used cudarc 0.19.4. Its mandatory loader falls outside the Rust dependency
policy. Keep that evidence separate. Direct loading adds local ownership
of ABI declarations, dynamic symbols, contexts and teardown. Keep the
[API subset](../../../accelerators/cuda/src/device/runtime/ffi.rs) private,
check missing symbols and fault paths and requalify every transport change.

Use an isolated, locked [workspace](../overview.md#dependency-rules).
CPU stays the default. Reject an unavailable request. Never select a
different backend silently or ship native libraries without approval.
Record actual target, hardware, precision and compiler settings.

Keep state resident, verify wet-front halos and require all 17 frozen
comparisons plus the matched gorge timings. Measure end-to-end software
cost separately. Update D1 first. Reconsider the choice on any failed gate.

[U4 failed](../../science/patch-trial.md#decision-on-30-december-2026).
Keep pressure workspace and signed vertical state replaceable. Do not
put layer counts in the public contract. This decision covers D1 only.
