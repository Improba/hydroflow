# Device transport measurements

The [protocol](trial-protocol.md) was pinned at `a55db06` on top of
`5b5d2a1`. The [comparison rules](../../../../docs/science/device-agreement.md)
and all 17 CPU trajectories precede this trial. The trial source, Cargo
locks, application inputs, executable, logs, arrays and individual scores
are retained separately under the protocol revision. No native dependency
was added to the application or engine.

## Build feasibility

The probes ran on the reference Linux host with Rust 1.93.1. A successful
Cargo check covers the chosen dependencies and feature set only.

| Candidate | Observation | Remaining work |
|---|---|---|
| wgpu 31.0.1 | Rust host checked. Naga produced Vulkan shaders in both precisions and refused missing Float64 capability. The device trial requests timestamps and explicit Float64 support for double precision. | Maintain WGSL separately. The probe rejected direct `cbrt`, `hypot` and double-precision `pow`. The pilot kept friction on the CPU. |
| CubeCL 0.11.4 | Both candidate locks resolved packages requiring Rust 1.95. The older 0.10.0 Vulkan dependency check passed. The older CUDA check was interrupted to release the host before timing. | Requires a toolchain or version decision, macro and runtime validation and verification of generated code. No CubeCL timing or hydraulic result. |
| cudarc 0.19.4 | Rust driver binding checked. The host linker cache exposes the driver. The executable search found no `nvcc`. LLVM produced test PTX for two scalar types. A local NVRTC 12.8.93 distribution was then found outside the system search path and checked against its installation record. | NVIDIA-specific. Distinguish runtime compilation from driver-only operation. No permission to bundle a runtime is assumed. |

## What ran

The disposable host calls the D1 bed reconstruction, boundary traces,
CFL selection, time clipping, projection and Manning update. The
device kernel recomputes each interior face for both adjacent cells,
uses HLLC with the Xia correction and updates the three fields.
It checks outgoing depth and rejected predictions. The host supplies
perimeter fluxes and reads all cells after each step. This trial does
not support periodic boundaries. It does not use CPU row repetition
on the device. An entirely stationary dry step can advance without
a dispatch.

Even in the single-precision trial, bed differences are formed in
binary64 before conversion. The high-datum control tests that design.
It cannot validate differencing two absolute elevations in binary32.
Closed-basin intervals carry the previous endpoint, including its
error, through all 100 intervals.

Vulkan timestamps bracket the compute pass. The host timer around a
device step also covers packing, staging, encoding, submission, the wait
for mapped output and decoding. The wait overlaps execution. Subtracting
the device time gives combined overhead, not a pure bus transfer time.
The outer timer includes input loading, first-use setup, integration and
uncompressed field writes through flush. It excludes process teardown,
the summary, comparison and product archive generation. The process
timer also includes startup and teardown, with polling granularity.
Archive and display targets remain separate.

## Agreement and cost

The [lock inventory](library-probes.json) covers the feasibility checks.
The [full Vulkan report](transport.json) records the release executable
and source hashes, adapter, per-case timers, disagreements and transfer
counters. Device identity was checked on each attempt. A separate A02
startup check passed on CPU and in both device precisions.

| Path | Standard | Extended, including standard | Failed cases |
|---|---:|---:|---|
| CPU replay | 6/6 | 17/17 | None |
| Vulkan binary32 transport | 5/6 | 12/17 | A03, both L02 trajectories, gorge, higher friction |
| Vulkan binary64 transport | 6/6 | 16/17 | L02 planar |

A03 in binary32 missed the local depth limit at 1.422 mm against
0.438 mm. The high-datum lake passed, with a binary32 peak depth
difference below 8e-9 m. On the gorge, binary32 missed by a much
larger amount, reaching 83.61 mm against 1 mm. Its higher-friction
variant also exceeded the wet-mask depth gate. Binary64 reached
5.48 mm on L02 planar against a limit just under 0.01 mm. Matching
the number of accepted steps there did not preserve the trajectory.

The following times are seconds. GPU columns give outer wall time
followed by compute-pass time. CPU used one worker for the bridge
and six for both gorge studies.

| Case | CPU | Vulkan binary32 | Vulkan binary64 |
|---|---:|---:|---:|
| Bridge | 0.134 | 0.290 / 0.005 | 0.332 / 0.027 |
| Bridge repeat | 0.141 | 0.321 / 0.005 | 0.307 / 0.027 |
| Gorge | 50.461 | 390.123 / 7.112 | 434.972 / 72.021 |
| Higher friction | 48.182 | 379.941 / 6.809 | 430.497 / 71.885 |

On the gorge, CPU time divided by binary64 wall time was 0.116.
The 30,383 dispatches sent 235.30 GB and read back 233.34 GB,
including timestamps. Device step calls took 303.18 s including
231.16 s outside the measured compute passes. Even the dispatch time
alone exceeded the CPU run. Production work must reduce both round
trips and work on inactive cells. Do not rank implementations from
isolated timings on a shared laptop. These are separate from the
[product benchmark](cpu-results.md).

## Paired arithmetic diagnostic

After the Vulkan failures, freeze the [follow-up rule](contraction.md).
The first launcher lacked an isolated Python import path and stopped
before any device attempt. The corrected [CUDA run](contraction.json)
used the same host integration and compared four CPU-verified inputs
with two NVRTC settings. The uncontracted run passed all four. Its
saved field arrays exactly matched the corresponding new CPU arrays.
Allowing multiply-add contraction failed L02 planar with a 5.90 mm
maximum depth difference. Both settings passed A02, A03 and L02 radial.
This pair isolates permission to contract within this build. It does
not identify which instruction first differed or isolate the reason
for the Vulkan failure.

On uncontracted L02 planar, 7,571 launches took 1.46 s of measured
kernel time and 1.63 s and 1.44 s in upload and download event spans,
respectively. Wall time was 42.99 s. Event spans exclude much of the
host work, including copying mapped results. This diagnostic provides
no evidence of an application speedup.

## Decision inputs

The [O9 decision](../../../../docs/architecture/adr/device-transport.md)
selects only the next implementation candidate. Vulkan used 173 lines
of WGSL and 462 lines of Rust binding code. CUDA used 180 lines of
device code and 397 binding lines. Both needed 168 lines of trial
integration plus access to the D1 face values. Maintaining either
requires independent parity checks for each change to fluxes,
reconstruction, bed force, wetting and time integration. Keep only one
device implementation. Place it outside the engine dependency graph.

The `physics_reports` object in [the measurement](transport.json)
pins the SHA-256 of each input to this decision. [U2](../../research/vertical-reference.json)
checks the analytical comparator. [U3](../../research/uniform-modes.json)
admits a uniform trial. [U4](../../research/patch-trial.json)
rejected the change of order on the returning packet. The [distant
request](../../../../docs/science/distant-results.md) establishes only
a uniform saving. Keep D1 replaceable. No device claim extends to
signed vertical state, pressure or varying column resolution.

## Reproduction on the reference host

Restore the retained `trial` and `strict` directories under `.work` at
the protocol revision. Use the original reference and scaling archives
described in [the oracle report](agreement.md) in the sibling evidence
store. Compare the source and input digests before running. Set `PY`
to Python 3.12.3 with NumPy 2.6.0 and `NVRTC` to the verified local
library directory. Use new output directory names. The driver validates
affinity, input identity, CPU agreement and per-run timeouts.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
for pilot in trial strict
do
  (cd ".work/$pilot" && taskset -c 0,1,3,6,8,10 nice -n 10 cargo build --offline --locked --release -j 6)
done
taskset -c 0,1,3,6,8,10 nice -n 10 "$PY" -IB .work/trial/evaluate.py smoke startup
taskset -c 0,1,3,6,8,10 nice -n 10 "$PY" -IB .work/trial/evaluate.py full sweep
taskset -c 0,1,3,6,8,10 nice -n 10 env LD_LIBRARY_PATH="$NVRTC" "$PY" -IB .work/strict/diagnose.py contractions
```

The source is disposable and lives outside Git. A clean checkout alone
can inspect the measurements but cannot regenerate them. Retain the
pinned sources and external inputs. Second device, real cluster and
rented GPU trials were not run. Full valley and CAP-1 remain open.
