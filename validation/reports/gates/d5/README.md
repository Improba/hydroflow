# GPU access at D5 entry

See the [CPU measurements and branch decision](cpu-results.md) for what follows this probe.
The [agreement report](agreement.md) freezes the CPU controls before device trials.

Run the [local CUDA probe](../../../../scripts/probe_gpu.py) from the repository
root on 64-bit Linux. It uses Python's standard library and the installed NVIDIA
driver. It checks access to one CUDA-visible device, ordinal 0 by default.

```sh
python3 -B scripts/probe_gpu.py
```

The probe makes a CUDA context current, allocates 32 device bytes, and copies a
fixed byte sequence from host to device and back. A pass requires byte-for-byte
equality and successful release of the allocation and context. The JSON goes to
standard output. Exit status 0 means pass and 1 means the probe failed at a stage
listed in the report. An optional `--device` selects a different visible ordinal.

- The [native reference run](gpu-access-native.json) passed on the RTX 4070 Laptop
  GPU specified by [V5](../../../../docs/plans/decisions.md#2-current-defaults-v).
- The [restricted run](gpu-access-sandbox.json) on the same workstation failed
  with `CUDA_ERROR_NO_DEVICE` at `cuInit`. The session needed access outside its
  sandbox for the native run.

The [D5 hardware check](../../../../docs/plans/archive/d5.md#3-entry-requirements)
covers driver access and device memory transfers. Backend selection, solver
agreement and performance have separate evidence requirements in the D5 plan.
Run the CPU-only controls with `python3 -B -m unittest discover -s scripts/tests -p test_probe_gpu.py`.
