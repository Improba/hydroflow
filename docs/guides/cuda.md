# Run a hydraulic study on CUDA

Choose the CPU for the supplied gorge on the reference laptop. It was
faster in the [original comparison](../../validation/reports/gates/d5/execution.md)
and in both [repeat pairs](../../validation/reports/gates/d5/observation.md).
The CUDA companion skips transfers of all-zero rows while preserving
every observation. A fully wet grid can cost more to transfer.

Select `cuda` when launching a `swe_2d` study through the [CLI](cli.md) or
[local HTTP API](../contracts/http.md). The default is `cpu`. Use the same
Study JSON for either target. The resolved study digest identifies the input
independently of the execution target.

## Install the optional runner

Use Linux x86_64 with an NVIDIA GPU that supports binary64 and a compatible
NVIDIA driver. The host needs `libcuda.so.1` and NVRTC 12 (`libnvrtc.so.12`
and its dependencies). NVRTC compiles the kernel when the runner opens the
device. HydroFlow loads these system libraries at runtime.

From the repository root, build both runners and the launchers from the same
checkout with the same Rust toolchain. These commands use the default Cargo
target directories.

```sh
cargo build --locked --release -p hydroflow-app -p hydroflow-cli -p hydroflow-server --bins
cargo build --locked --manifest-path accelerators/cuda/Cargo.toml \
  --features runner --release --bin hydroflow-cuda-runner
cp accelerators/cuda/target/release/hydroflow-cuda-runner target/release/
```

Keep `hydroflow-cuda-runner` beside `hydroflow-runner` in the same directory
as the CLI and server. When running on CPU alone, the first build command
provides everything needed.

If the system loader cannot find NVRTC, set `HYDROFLOW_NVRTC_DIR` to the
absolute path of the single directory containing `libnvrtc.so.12` before
starting the CLI or server. Put driver libraries on the system loader's
search path. The launcher sets the companion's `LD_LIBRARY_PATH` from
`HYDROFLOW_NVRTC_DIR` and clears any inherited value.

The runner opens the first visible CUDA device. Set `CUDA_VISIBLE_DEVICES`
in the CLI or server's environment to make the desired device visible first.
For HTTP, the server host supplies the libraries and device. Restart the
server after changing its environment.

## Launch and inspect

Run the supplied [hydraulic example](../../crates/hydroflow-model/examples/hydraulic.json).
The CLI prints the run ID to standard error and the terminal manifest to
standard output.

```sh
study=crates/hydroflow-model/examples/hydraulic.json
target/release/hydroflow --root .work/cuda-cli run "$study" --target cuda
target/release/hydroflow --root .work/cuda-cli run "$study" --target cpu
```

For HTTP, start the loopback server and send the Study JSON as the body.

```sh
target/release/hydroflow-server --root .work/cuda-http --port 8080
```

In another terminal, launch the same study. HTTP `202` returns `run_id`
and `resolved_study_sha256`. Set `id` to the returned CUDA run ID to follow
its events and inspect its manifest.

```sh
study=crates/hydroflow-model/examples/hydraulic.json
base=http://127.0.0.1:8080/api/v1
curl --fail-with-body --json "@$study" "$base/runs?target=cuda"
curl --fail-with-body --json "@$study" "$base/runs?target=cpu"
id=replace-with-cuda-run-id
curl -N "$base/runs/$id/events"
curl "$base/runs/$id"
```

In a CUDA manifest, check `engine.execution.target` for `cuda`, `device` for
the adapter name, and `build` for the CUDA driver API version, NVRTC version,
architecture and arithmetic settings. `engine.precision` records `f64`.

## Resume an interrupted run

Use the ID of an `interrupted` run with a verified [checkpoint](../contracts/resume.md).
The CLI command is `hydroflow --root PATH resume ID`. For HTTP, send
`POST /api/v1/runs/ID/resume` with an empty body. Resume selects the target
from the parent manifest and checks the recorded engine and CUDA device and
build information. The recorded adapter name identifies the model. Two cards
with the same name and build settings are equivalent for this check.
Keep the same installation and device configuration.
A successful continuation has a new run ID and records the parent in
`resumed_from`. An unavailable or incompatible backend causes an error.

## Diagnose availability errors

Before queuing a CUDA run, HydroFlow checks the companion by compiling the
kernel and running a small calculation on the selected device. An unavailable
target produces a CLI diagnostic or an HTTP `400` response with a JSON
`message`. An explicit CUDA request runs on CUDA only.

| Diagnostic | Action |
|---|---|
| `CUDA runner is not installed` or `Could not start hydroflow-cuda-runner` | Check the companion is beside the CPU runner and is executable. |
| `Incompatible CUDA runner` | Rebuild and install the launchers and runners from the same checkout with the same Rust toolchain. |
| `libcuda.so.1` cannot be loaded | Check the NVIDIA driver installation and the loader configuration on the launch host. |
| `libnvrtc.so.12` cannot be loaded or NVRTC compilation fails | Check the NVRTC 12 installation, library directory and support for the selected GPU architecture. |
| No CUDA device is visible | Check device access for the launching user and the `CUDA_VISIBLE_DEVICES` setting. An empty value hides all devices. |
| Invalid target | Use one case-sensitive `--target cpu` or `--target cuda` on the CLI, or one `target` query parameter on HTTP. |

## Interpret results

CUDA uses the [D1 depth-averaged model](../science/models/shallow-water-2d.md)
and binary64 arithmetic. Compare CPU and CUDA fields against the
[case-specific tolerances](../../validation/reports/gates/d5/agreement.md).
The normal [study and archive limits](../contracts/resume.md#choose-a-sampling-period)
and [model limitations](../science/limits.md) apply. The launch options in
this guide are for individual CLI and HTTP runs.

## Verify the installation

For a quick check, run the supplied example above and inspect its execution
metadata. For numerical qualification, prepare the pinned
[comparison inputs and fields](../../validation/reports/gates/d5/agreement.md)
and the local [software profile](../testing.md). Set
`HYDROFLOW_CUDA_PYTHON` to an absolute Python executable with NumPy
and `HYDROFLOW_CUDA_REFERENCE` to the absolute frozen directory containing
`manifest.json`, inputs and fields. Keep the loader settings from installation.
Run `scripts/validate.sh logiciel` to build a private companion and exercise
both interfaces on the dry-bed release. The receipt is under
`.work/cuda-*/controls/`. Omitting both variables skips the device checks.
A system-wide NVRTC install may prevent the missing-compiler control.
Such a result is inconclusive. Use a host with a private compiler directory
to exercise that control without altering the system.
