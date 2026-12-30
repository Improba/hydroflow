"""Export the registered synthetic CPU trajectories through the verification CLI."""

from dataclasses import dataclass
import hashlib
import json
import math
from pathlib import Path
import stat
import struct
import subprocess
import tempfile
from typing import BinaryIO

import numpy as np


FULL = {"a02", "a03", "a09-x", "a09-y", "high-lake"}
FINAL = {"r02-x", "r02-y", "l01-stoker-x", "l01-stoker-y", "l01-ritter-x", "l01-ritter-y"}
# Accepted-update caps for the ten-period trajectories from xtask/src/execution/wet/basins.rs.
BASIN_CAPS = {"l02-planar": 45035, "l02-radial": 4503}
FIELDS = ("h", "qx", "qy")
VOLUMES = ("inflow_m3", "outflow_m3", "backflow_m3")
WARNINGS = ("first_backflow_s", "first_approximate_outflow_s")
HEADER = struct.Struct("<Qd")
FLOAT = np.dtype("<f8")
MAX_TRACE_BYTES = 1024**3
MAX_STUDY_BYTES = 32 * 1024**2
MAX_CELLS = 240_000
MAX_STEPS = 100_000


@dataclass(frozen=True)
class _Trace:
    times: list[float]
    steps: int
    balance: dict | None
    sha256: str
    endpoint: np.ndarray


def _require(condition, message):
    if not condition:
        raise ValueError(message)


def _object(pairs):
    value = dict(pairs)
    _require(len(value) == len(pairs), "duplicate JSON object key")
    return value


def _invalid_constant(token):
    raise ValueError(f"invalid JSON constant {token}")


def _decode(raw):
    return json.loads(raw, object_pairs_hook=_object, parse_constant=_invalid_constant)


def _number(value):
    return type(value) in (float, int) and math.isfinite(value)


def _positive_zero(value):
    return value == 0.0 and math.copysign(1.0, value) == 1.0


def _study(path):
    with path.open("rb") as source:
        raw = source.read(MAX_STUDY_BYTES + 1)
    _require(len(raw) <= MAX_STUDY_BYTES, "study exceeds the CLI size cap")
    study = _decode(raw)
    _require(isinstance(study, dict), "expected a study object")
    nx, ny = study.get("nx"), study.get("ny")
    _require(type(nx) is int and type(ny) is int and nx > 0 and ny > 0, "invalid grid dimensions")
    cells = nx * ny
    _require(cells <= MAX_CELLS, "grid exceeds the CLI cell cap")
    for key in ("dx", "dy", "gravity", "dry_depth"):
        value = study.get(key)
        _require(_number(value) and value > 0, f"invalid study {key}")
    _require(study["dx"] == study["dy"], "oracle studies require square cells")
    _require("boundaries" not in study or isinstance(study["boundaries"], dict), "invalid study boundaries")
    frames = []
    for field in FIELDS:
        values = study.get(field)
        _require(isinstance(values, list) and len(values) == cells and all(map(_number, values)),
                 f"expected {cells} finite initial values for {field}")
        frames.append(values)
    initial = np.asarray(frames, dtype=FLOAT)
    _require(not (initial[0] < 0).any(), "negative initial depth")
    # The solver retains inactive depth and projects inactive momentum to positive zero.
    initial[1:, initial[0] <= study["dry_depth"]] = 0.0
    return raw, study, initial


def _schedule(path, study):
    raw = path.read_bytes()
    times = _decode(raw)
    _require(isinstance(times, list) and len(times) == 101 and all(map(_number, times)),
             "expected 101 finite absolute sampling times")
    times = list(map(float, times))
    _require(_positive_zero(times[0]) and all(a < b for a, b in zip(times, times[1:])),
             "sampling times must increase from positive zero")
    _time_stop(study, times[1])
    _require("boundaries" not in study, "L02 trajectories require the default closed walls")
    return times, hashlib.sha256(raw).hexdigest()


def _time_stop(study, time):
    stop = study.get("stop")
    _require(isinstance(stop, dict) and stop.keys() == {"time"}
             and _number(stop["time"]) and stop["time"] == time, f"expected a time stop at {time} s")


def _step_stop(study):
    stop = study.get("stop")
    _require(isinstance(stop, dict) and stop.keys() == {"steps"}
             and type(stop["steps"]) is int and 1 <= stop["steps"] <= MAX_STEPS,
             "expected an accepted-step stop within the CLI cap")
    return stop["steps"]


def _balance(summary, study, elapsed):
    if "boundaries" not in study:
        _require("boundary_balance" not in summary, "unexpected boundary balance for default walls")
        return None
    balance = summary.get("boundary_balance")
    _require(isinstance(balance, dict) and balance.keys() == {*VOLUMES, *WARNINGS},
             "missing or malformed boundary balance")
    for key in VOLUMES:
        _require(_number(balance[key]) and balance[key] >= 0, f"invalid boundary balance {key}")
    for key in WARNINGS:
        value = balance[key]
        _require(value is None or (_number(value) and 0 <= value < elapsed),
                 f"invalid boundary warning time {key}")
    backflow = balance["backflow_m3"]
    _require(backflow <= balance["inflow_m3"] and (backflow == 0 or balance["first_backflow_s"] is not None),
             "inconsistent backflow volume or warning")
    if "outflow" not in study["boundaries"].values():
        _require(backflow == 0 and all(balance[key] is None for key in WARNINGS),
                 "unexpected free outlet diagnostics with no free outlet")
    return balance


def _summary(raw, study, budget, endpoints):
    summary = _decode(raw)
    expected = {"steps", "elapsed_s"}
    if not endpoints:
        expected.update(("requested_threads", "effective_threads"))
    if "boundaries" in study:
        expected.add("boundary_balance")
    _require(isinstance(summary, dict) and summary.keys() == expected, "unexpected CLI summary fields")
    if not endpoints:
        for key in ("requested_threads", "effective_threads"):
            _require(type(summary[key]) is int and summary[key] == 1, f"unexpected {key} in CLI summary")
    steps, elapsed = summary["steps"], summary["elapsed_s"]
    _require(type(steps) is int and 1 <= steps <= min(MAX_STEPS, budget),
             f"CLI reported {steps} updates outside the accepted step budget of {budget}")
    _require(_number(elapsed) and elapsed > 0, "invalid elapsed time in CLI summary")
    stop = study["stop"]
    if "steps" in stop:
        _require(steps == stop["steps"], "CLI summary differs from the accepted-step stop")
    else:
        _require(elapsed == stop["time"], "CLI elapsed time differs from the requested time stop")
    return steps, float(elapsed), _balance(summary, study, elapsed)


def _read_trace(source, destination, initial, dry_depth, steps, elapsed, endpoints, append_initial):
    size = HEADER.size + initial.nbytes
    indices = (0, steps) if endpoints else range(steps + 1)
    expected_size = len(indices) * size
    info = source.stat()
    _require(stat.S_ISREG(info.st_mode) and info.st_size == expected_size <= MAX_TRACE_BYTES,
             f"incorrect trace size: got {info.st_size} bytes, expected {expected_size}")
    times = []
    digest = hashlib.sha256()
    with source.open("rb") as records:
        for step in indices:
            record = records.read(size)
            _require(len(record) == size, f"truncated trace at step {step}")
            index, time = HEADER.unpack_from(record)
            _require(index == step, f"expected trace step {step}, found {index}")
            if step == 0:
                _require(_positive_zero(time), "trace initial time must be positive zero")
            else:
                _require(math.isfinite(time) and times[-1] < time <= elapsed,
                         f"invalid or non-increasing trace time at step {step}")
                _require((time == elapsed) == (step == steps),
                         f"trace step {step} disagrees with final time {elapsed} s")
            payload = memoryview(record)[HEADER.size:]
            frame = np.frombuffer(payload, dtype=FLOAT).reshape(initial.shape)
            _require(np.isfinite(frame).all(), f"nonfinite field at step {step}")
            if step == 0:
                _require(np.array_equal(frame.view("<u8"), initial.view("<u8")),
                         "trace differs from the expected initial fields")
            _require(not (frame[0] < 0).any(), f"negative depth at step {step}")
            inactive = frame[0] <= dry_depth
            _require(not frame[1:, inactive].view("<u8").any(), f"nonzero inactive discharge at step {step}")
            digest.update(record)
            times.append(time)
            if step != 0 or append_initial:
                destination.write(payload)
        _require(not records.read(1), "trailing trace data")
    return times, digest.hexdigest(), frame


def _run_trace(cli, scratch, raw, study, initial, destination, *, budget, endpoints, append_initial=True):
    command = "verify-2d-final" if endpoints else "verify-2d"
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        work = Path(work)
        input_path = work / "study.json"
        run = work / "run"
        input_path.write_bytes(raw)
        args = [cli, command, input_path, run]
        if not endpoints:
            args.extend(("--threads", "1"))
        result = subprocess.run(args, capture_output=True, check=False)
        _require(result.returncode == 0,
                 f"{command} exited {result.returncode}: {result.stderr.decode(errors='replace').strip()}")
        steps, elapsed, balance = _summary(result.stdout, study, budget, endpoints)
        times, digest, frame = _read_trace(run / "trace.bin", destination, initial, study["dry_depth"],
                                           steps, elapsed, endpoints, append_initial)
    return _Trace(times, steps, balance, digest, frame)


def _chain(cli, scratch, raw, study, initial, destination, times, budget):
    total_steps = 0
    digests = []
    for tick in range(1, len(times)):
        elapsed = times[tick] - times[tick - 1]
        try:
            _require(total_steps < budget, "exhausted the accepted step budget")
            _time_stop(study, elapsed)
            trace = _run_trace(cli, scratch, raw, study, initial, destination, budget=budget - total_steps,
                               endpoints=True, append_initial=tick == 1)
        except (ValueError, OSError) as exc:
            raise ValueError(f"interval {tick} ending at {times[tick]} s: {exc}") from exc
        total_steps += trace.steps
        digests.append(trace.sha256)
        if tick + 1 < len(times):
            initial = trace.endpoint
            study.update(zip(FIELDS, initial.tolist()))
            study["stop"] = {"time": times[tick + 1] - times[tick]}
            raw = json.dumps(study, allow_nan=False, separators=(",", ":")).encode("utf-8")
    return total_steps, digests


def _header(destination: BinaryIO, shape):
    np.lib.format.write_array_header_2_0(destination, {
        "descr": FLOAT.str, "fortran_order": False, "shape": shape,
    })


def _export_case(cli, inputs, output, key):
    raw, study, initial = _study(inputs / f"{key}.json")
    metadata = {field: study[field] for field in ("nx", "ny", "dx", "gravity", "dry_depth")}
    metadata.update(input_sha256=hashlib.sha256(raw).hexdigest(), workers=1)
    endpoints = key not in FULL
    provenance = {"command": "verify-2d-final" if endpoints else "verify-2d"}
    times = None
    if key in BASIN_CAPS:
        times, provenance["schedule_sha256"] = _schedule(inputs / f"{key}-times.json", study)
        count = len(times)
    elif endpoints:
        _time_stop(study, 6.0)
        count = 2
    else:
        count = 1 + _step_stop(study)
        _require(count * (HEADER.size + initial.nbytes) <= MAX_TRACE_BYTES,
                 "requested full trace exceeds the CLI size cap")
    with tempfile.TemporaryDirectory(dir=output, prefix=".oracle-traces-") as temporary:
        scratch = Path(temporary)
        path = scratch / f"{key}.npy"
        with path.open("wb") as destination:
            _header(destination, (count, len(FIELDS), study["ny"], study["nx"]))
            if times is None:
                trace = _run_trace(cli, scratch, raw, study, initial, destination, budget=MAX_STEPS,
                                   endpoints=endpoints)
                provenance["trace_sha256"] = trace.sha256
                metadata.update(times=trace.times, steps=trace.steps, balance=trace.balance)
            else:
                steps, digests = _chain(cli, scratch, raw, study, initial, destination, times,
                                        BASIN_CAPS[key])
                provenance["interval_trace_sha256"] = digests
                metadata.update(times=times, steps=steps, balance=None)
        path.replace(output / path.name)
    return dict(metadata, provenance=provenance)


def export(cli: Path, inputs: Path, output: Path, keys: list[str]) -> dict:
    """Export south-first h, qx and qy in SI units as binary64 NPY arrays and return their metadata."""
    supported = FULL | FINAL | BASIN_CAPS.keys()
    _require(set(keys) <= supported and len(set(keys)) == len(keys), "unknown or duplicate CPU oracle key")
    _require(output.is_dir(), "CPU oracle output directory must already exist")
    cli = cli.resolve()
    results = {}
    for key in keys:
        try:
            results[key] = _export_case(cli, inputs, output, key)
        except (ValueError, OSError, OverflowError) as exc:
            raise ValueError(f"{key}: {exc}") from exc
    return results
