# Resident CUDA with the system driver

The [revised O9 decision](../../../../docs/architecture/adr/device-transport.md)
keeps the CPU oracle and the CUDA kernel. On Linux x86_64 the optional
backend resolves the installed CUDA driver and NVRTC 12 directly.
It no longer depends on cudarc or its loader. The project now owns the
native signatures, context handling and error paths. No new Rust licence
or redistributable NVIDIA component is required for this source build.

## Numerical results

The [new run](driver.json) at `11fd4496dd1e1cf57342417aaae94a837376117a`
followed the [driver protocol](driver-protocol.md). Both the [CPU replay](driver-replay.json)
and [device run](driver-scores.json) passed all six standard comparisons
and all 17 extended comparisons on the reference laptop. The extended
set includes the planar and radial basins.
No thresholds changed. Check the per-case metrics before inferring
accuracy. The CPU comparison does not address agreement with nature.

The 34 qualification field digests also match their respective
counterparts in the [earlier loader trial](resident.json). This is
a repeatability observation on the reference host. Cross-target
agreement remains a tolerance guarantee. The gorge depth maximum
difference was 1.8762 micrometres against a 1 mm limit. Initial
qualification transferred 1,962,752,000 bytes to the device and
5,424,093,504 bytes back, including 238,080,000 bytes of saved states.

## Matched gorge runs

| First target | Six-worker CPU wall (s) | GPU wall (s) | GPU setup (s) | GPU kernels (s) | CPU / GPU |
|---|---:|---:|---:|---:|---:|
| CPU | 51.924 | 22.267 | 2.247 | 16.209 | 2.332 |
| GPU | 54.941 | 20.467 | 0.301 | 16.174 | 2.684 |
| CPU | 49.808 | 22.319 | 2.268 | 16.229 | 2.232 |

The median paired speedup was **2.332×**. Differences between this
ratio and the [first campaign](resident.md) include CPU time variation.
The experiment does not isolate a speed advantage of either loader.

Wall time includes setup, host work, transfers, synchronization and
raw outputs. The event and setup columns describe components
within the wall measurement. Each repeat passed the numerical checks
and matched its own target's qualification field digest. Process
startup, product diagnostics, checkpointing and final archive delivery
are outside these timings. Small requests can be slower on CUDA.
The [valley trial](valley.md) concerns a different CPU-only build and
a different domain. No CAP-1 result follows from either trial.

## Controls

In the [native tests](../../../../accelerators/cuda/src/device/runtime/tests.rs),
two sessions ran interleaved with another context current. The calling
thread recovered its prior context and a session moved to a different
thread. Injected partial initialization and post-transfer failures
checked cleanup and invalidation. Separate tests exercised missing
libraries, missing symbols and compilation rejection. All six loader
and runtime tests and the four [hydraulic tests](../../../../accelerators/cuda/tests/resident.rs)
passed. These tests cover the exercised paths on one host.

Run the [same commands and inputs](resident.md#controls-and-reproduction)
at the new revision. For negative controls run the resulting example
on A02 in two empty directories. With `CUDA_VISIBLE_DEVICES=""`, driver
initialization reported `CUDA_ERROR_NO_DEVICE`. With an empty
`LD_LIBRARY_PATH` on the reference laptop, the loader could not find
`libnvrtc.so.12`. Both commands failed, wrote zero field bytes and
produced no summary. Systems with NVRTC on the default search path
require a separate environment without that library for this check.

The [dependency check](../../../../scripts/check_accelerator.py) matches
the reviewed manifest and lock, including the test-only bytemuck crate,
without compiling GPU code on hosted CI. The public execution record
omits the physical device UUID and includes the original report digest.
Raw receipts and executables remain outside Git.
