"""Audit the complete physical-space Q12-E trajectories against the discrete solution."""

import json
from hashlib import file_digest
from pathlib import Path
import subprocess
import sys

import numpy as np

if __package__:
    from . import distant_observations as obs, distant_oracle as oracle, spacing_scoring as s
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import distant_observations as obs
    import distant_oracle as oracle
    import spacing_scoring as s

HERE = Path(__file__).resolve().parent
ANALYTICAL = s.REFERENCE.with_name("spacing-results.json")
PIN = "ca64bc57e4955d39f266ebd6a8fda6aed6c81f4a484c6306744053063cd937e9"
COLUMNS = dict(one=1, reduced=2, cubic=2, quintic=3)
CELLS, SAVES, FIRST = 8192, 1793, 960
ROW = 1 + 3 * CELLS
SIZE = 8 * ROW * SAVES
LIMIT, SCALE = s.ref.CHECK, s.ref.A


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def prior(folder):
    replay = folder / "analytical.json"
    with replay.open("xb") as file:
        subprocess.run([sys.executable, "-I", "-B", HERE / "measure_spacing.py"], stdout=file, check=True)
    require(digest(ANALYTICAL) == digest(replay) == PIN, "analytical baseline differs")
    return PIN


def work(record, space, path):
    expected = dict(cells=CELLS, steps=7168, saves=SAVES, coefficients=COLUMNS[space],
                    midpoint_solves=7168, endpoint_solves=SAVES, factorizations=2, launch_solves=0,
                    retries=0, iterations=0, estimates=0, transfers=0, bytes=SIZE)
    require(record == expected and all(type(v) is int for v in record.values()), "wrong work counts")
    require(path.stat().st_size == SIZE, "wrong trace length")


def read_trace(path):
    require(path.stat().st_size == SIZE, "wrong trace length")
    trace = np.memmap(path, dtype="<f8", mode="r", shape=(SAVES, ROW))
    check_times(trace[:, 0])
    return trace[:, 1:].reshape(SAVES, 3, CELLS)


def check_times(times):
    require(np.array_equal(times, np.arange(SAVES) / 8), "incorrect output times")


def discrepancy(x, y, scale):
    require(x.shape == y.shape and x.dtype == y.dtype, "incompatible evidence")
    delta = float(np.max(np.abs(x - y))) / scale
    require(0 <= delta <= LIMIT, f"scaled discrepancy {delta} exceeds {LIMIT}")
    return delta


def merge_max(target, key, value):
    require(0 <= value <= LIMIT, f"{key} residual {value} exceeds {LIMIT}")
    target[key] = max(target.get(key, 0.), float(value))


def check_launch(path, expected, space):
    cols = COLUMNS[space]
    require(path.stat().st_size == (CELLS + 1) * cols * 8, "wrong face diagnostic length")
    launch = np.fromfile(path, dtype="<f8").reshape(CELLS + 1, cols)
    require(np.array_equal(launch[0], launch[-1]), "open periodic seam")
    return discrepancy(launch, expected, SCALE)


def compare(trace, modes):
    native, errors, spectral = {}, {}, {}
    samples = {p: {k: [] for k in s.FIELDS} for p in s.PROBES}
    for lo in range(0, SAVES, 32):
        hi = min(SAVES, lo + 32)
        block = trace[lo:hi]
        exact = oracle.cells(modes, lo, hi)
        recovered, probes, residuals = obs.observe(block)
        require(len(recovered) == 3 and residuals, "incomplete spectral evidence")
        for i, key in enumerate(s.FIELDS[:3]):
            merge_max(native, key, discrepancy(block[:, i], exact[:, i], SCALE))
            merge_max(errors, "mode_" + key, discrepancy(recovered[i], modes[i][lo:hi], SCALE))
        for key, value in residuals.items():
            merge_max(spectral, key, value)
        for probe in s.PROBES:
            for field in s.FIELDS:
                samples[probe][field].append(probes[probe][field])
    point = oracle.point_modes(modes)
    meta = dict(times=s.ref.TIMES, modes=s.MODES, shear=0.)
    reference = s.observations(*point, **meta)
    observed = {}
    for probe in s.PROBES:
        observed[probe] = {}
        for field in s.FIELDS:
            series = np.concatenate(samples[probe][field])[FIRST:]
            observed[probe][field] = series
            errors[f"{probe}_{field}"] = discrepancy(series, reference[probe][field], 1.)
    return native, spectral, errors, observed, point


def audit(space, trace_path, launch_path, counts):
    work(counts, space, trace_path)
    trace = read_trace(trace_path)
    faces, modes = oracle.oracle(space, shear=0.)
    face_error = check_launch(launch_path, faces, space)
    native, spectral, errors, measured, point = compare(trace, modes)
    target = s.reference_histories()
    direct = s.score_candidate(space, *point, times=s.ref.TIMES, modes=s.MODES, shear=0.)
    results = {p: s.passage(p, measured[p], target[p]) for p in s.PROBES}
    for p in s.PROBES:
        independent = direct["probes"][p]
        require(results[p]["gates"] == independent["gates"], f"{p} signal gates differ")
        require(results[p]["lag_steps"] == independent["lag_steps"], f"{p} lag differs")
    return {
        "work": counts, "trace_sha256": digest(trace_path), "faces_sha256": digest(launch_path),
        "face_error": face_error, "cell_errors": native, "spectral_residuals": spectral,
        "replay_errors": errors, "scores": {"space": space, "probes": results},
    }


def refused(call):
    try:
        call()
    except ValueError:
        return True
    return False


def controls(folder, exe):
    checks = {k: bool(v) for k, v in obs.controls().items()}
    require(bool(checks), "missing observation controls")
    bad = folder / "short.bin"
    bad.write_bytes(b"short")
    checks["truncated"] = refused(lambda: read_trace(bad))
    times = np.arange(SAVES) / 8
    times[-2] = times[-1]
    checks["timestamp"] = refused(lambda: check_times(times))
    for value in (None, "unknown", "false", "0j", "NaN", "inf", "-0.5", "0.5", "1e-999"):
        tail = [] if value is None else [value]
        path = folder / "refused.bin"
        run = subprocess.run([exe, "spacing", "O", "one", *tail, path], capture_output=True)
        checks[f"shear_{value}"] = (run.returncode == 1 and not run.stdout and bool(run.stderr.strip())
                                     and not path.exists())
    for value in (None, False, "0", 0.1, np.nan, np.inf):
        checks[f"oracle_shear_{value}"] = refused(lambda: oracle.oracle("one", shear=value))
    _, valid = oracle.oracle("one", shear=0.)
    correct = oracle.cells(valid, SAVES - 2, SAVES)
    corrupt = correct.copy()
    corrupt[-1, 0, 27] += SCALE * 1e-6
    checks["late_off_probe"] = refused(lambda: discrepancy(corrupt, correct, SCALE))
    for fault in (oracle.missing_branch, oracle.wrong_pressure):
        wrong = oracle.cells(fault("one", shear=0.), SAVES - 2, SAVES)
        checks[fault.__name__] = refused(lambda: discrepancy(wrong, correct, SCALE))
    require(all(checks.values()), f"failed controls {[k for k, v in checks.items() if not v]}")
    return checks


def qualify(folder, exe, result):
    result["analytical_sha256"] = prior(folder)
    result["controls"] = controls(folder, exe)
    result["maximum_allowed_scaled_error"] = LIMIT
    records = result["records"] = {}
    for space in s.SPACES:
        faces = folder / f"{space}.faces"
        fields = folder / f"{space}.bin"
        subprocess.run([exe, "spacing-faces", "O", space, "0", faces], check=True)
        invocation = subprocess.check_output([exe, "spacing", "O", space, "0", fields])
        counts = json.loads(invocation)
        records[space] = audit(space, fields, faces, counts)
    decision = s.decide({k: v["scores"] for k, v in records.items()},
                        replay_errors={k: v["replay_errors"] for k, v in records.items()})
    result["decision"] = decision
    require(decision["status"] != "abstain", "incomplete numerical evidence")
