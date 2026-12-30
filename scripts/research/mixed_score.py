"""Audit full-spectrum probe histories and apply the frozen Q12-S signal gates."""

from functools import cache
from hashlib import file_digest, sha256
import json
from pathlib import Path
import tempfile

import numpy as np

if __package__:
    from . import distant_observations as obs, mixed_replay as replay, spacing_controls, spacing_scoring as s
else:
    import distant_observations as obs
    import mixed_replay as replay
    import spacing_controls
    import spacing_scoring as s


SAVES, FIRST = 1793, 960
ROW = 1 + 3 * obs.N
LIMIT = s.ref.CHECK
TIMES = np.arange(SAVES) / 8
CONTROL_RECORD = s.REFERENCE.with_name("spacing-controls.json")
CONTROL_HASH = "55f307fad18046ff6fe8facdfef89c0b107086e0ed7ee7d040f66631ed25b8a2"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def validate_conditions(current, shear):
    for name, value in (("current", current), ("shear", shear)):
        require(s.real_number(value) and not isinstance(value, np.timedelta64) and value == 0,
                f"known numeric zero {name} required")


def check_times(times):
    require(np.array_equal(times, TIMES), "incorrect native times")


def read_trace(path):
    require(path.stat().st_size == SAVES * ROW * 8, "wrong native payload length")
    native = np.memmap(path, dtype="<f8", mode="r", shape=(SAVES, ROW))
    check_times(native[:, 0])
    return native[:, 1:].reshape(SAVES, 3, obs.N)


def measure_error(observed, expected, scale=1., offset=0):
    """Report maximum scaled absolute error and the corresponding logical index."""
    require(observed.shape == expected.shape and observed.dtype == expected.dtype,
            "incompatible numerical evidence")
    with np.errstate(over="raise", invalid="raise"):
        error = abs(observed - expected) / scale
    require(error.size > 0 and np.isfinite(error).all(), "nonfinite or missing numerical evidence")
    indices = list(map(int, np.unravel_index(error.argmax(), error.shape)))
    maximum = float(error[tuple(indices)])
    indices[0] += offset
    return {"max": maximum, "index": indices}


def enforce_error(observed, expected, name, scale=1., offset=0):
    result = measure_error(observed, expected, scale, offset)
    require(result["max"] <= LIMIT, f"{name} disagreement {result} exceeds {LIMIT}")
    return result


def compare_histories(observed, expected, context, offset=0):
    require(set(observed) == set(expected) == set(s.PROBES), f"{context}: incomplete probes")
    errors = {}
    for name in s.PROBES:
        left, right = observed[name], expected[name]
        require(set(left) == set(right) == set(s.FIELDS), f"{context}: incomplete fields")
        errors[name] = {field: enforce_error(left[field], right[field], f"{context} {name} {field}",
                                              offset=offset) for field in s.FIELDS}
    return errors


def update_maxima(summary, block):
    for key, peak in block.items():
        if key not in summary or peak["max"] > summary[key]["max"]:
            summary[key] = peak


def spectral_maxima(block, offset):
    """Retain mean, Nyquist and other off-launch frequencies without imposing a cutoff."""
    with np.errstate(over="raise", invalid="raise"):
        spectrum = abs(np.fft.rfft(block, norm="forward") / (obs.CELL_AVERAGE * obs.A))
    require(np.isfinite(spectrum).all(), "nonfinite spectral evidence")
    outside = np.ones(spectrum.shape[-1], dtype=bool)
    outside[np.r_[0, obs.MODES, spectrum.shape[-1] - 1]] = False
    result = {}
    for category, modes in (("mean", [0]), ("nyquist", [spectrum.shape[-1] - 1]),
                            ("off_support", np.flatnonzero(outside))):
        for i, field in enumerate(obs.FIELDS):
            data = spectrum[:, i, modes]
            save, mode = np.unravel_index(data.argmax(), data.shape)
            result[f"{category}_{field}"] = {"max": float(data[save, mode]),
                                             "index": [offset + int(save), int(modes[mode])]}
    return result


def history_buffers():
    return {name: {field: np.empty(SAVES) for field in s.FIELDS} for name in s.PROBES}


def observations(trace):
    actual, direct = history_buffers(), history_buffers()
    spectral, errors = {}, {name: {} for name in s.PROBES}
    for lo in range(0, SAVES, 32):
        hi = min(lo + 32, SAVES)
        block = trace[lo:hi]
        _, observed, _ = obs.observe(block)
        independent = {name: replay.points(block, x) for name, x in replay.PROBES.items()}
        error = compare_histories(observed, independent, "direct Fourier observation", lo)
        for name in s.PROBES:
            update_maxima(errors[name], error[name])
            for field in s.FIELDS:
                actual[name][field][lo:hi] = observed[name][field]
                direct[name][field][lo:hi] = independent[name][field]
        update_maxima(spectral, spectral_maxima(block, lo))
    return actual, direct, errors, spectral


def same_record(actual, expected):
    """Compare frozen JSON schema and decisions exactly, allowing roundoff in floats."""
    if isinstance(expected, dict):
        return isinstance(actual, dict) and actual.keys() == expected.keys() and all(
            same_record(actual[k], v) for k, v in expected.items()
        )
    if isinstance(expected, list):
        return isinstance(actual, list) and len(actual) == len(expected) and all(
            same_record(a, b) for a, b in zip(actual, expected, strict=True)
        )
    if type(expected) is float:
        return s.real_number(actual) and bool(abs(actual - expected) <= LIMIT)
    if type(expected) is bool:
        return isinstance(actual, (bool, np.bool_)) and bool(actual) is expected
    return bool(actual == expected)


def compare_scores(actual, expected, context):
    require(actual.keys() == expected.keys(), f"{context}: missing metrics")
    errors = {}
    for key, value in actual.items():
        other = expected[key]
        if key in ("lag_status", "lag_steps", "lag_s", "gates", "passed") or value is None:
            require(value == other, f"{context}: {key} mismatch ({value!r} vs {other!r})")
        else:
            require(same_record(other, float(value)), f"{context}: {key} mismatch ({value!r} vs {other!r})")
            errors[key] = abs(float(value) - float(other))
    return errors


def score_histories(actual, independent, target, direct_target):
    results, direct, errors = {}, {}, {}
    for name in s.PROBES:
        results[name] = s.passage(name, actual[name], target[name])
        direct[name] = replay.passage(name, independent[name], direct_target[name])
        errors[name] = compare_scores(results[name], direct[name], f"{name} independent scorer")
    return results, direct, errors


def refused(operation):
    try:
        operation()
    except (ValueError, FloatingPointError):
        return True
    return False


def direct_observation_controls():
    probes = {**replay.PROBES, "centre": obs.ORIGIN}
    mean = np.array([.5, -.25, .75])
    nyquist = np.array([.125, -.375, .25])
    alternating = 1 - 2 * (np.arange(obs.N) % 2)
    k = 2 * np.pi * 1703 / obs.PERIOD
    speed = np.sqrt(np.tanh(k) / k)
    nyquist_speed = np.sqrt(np.tanh(np.pi / obs.H) / (np.pi / obs.H))
    amplitude = np.array([.75 + .5j, -.25 + .125j, .5 - .75j])
    edges = np.arange(obs.N + 1) * obs.H
    # Integrate the off-support harmonic over each cell using its antiderivative.
    average = np.diff(np.exp(1j * k * (edges - obs.LAUNCH))) / (1j * k * obs.H)
    harmonic = (amplitude[:, None] * average).real
    cases = np.stack((np.broadcast_to(mean[:, None], harmonic.shape),
                      nyquist[:, None] * (2 / np.pi) * alternating, harmonic))
    checks = {}
    for name, x in probes.items():
        row = replay.points(obs.A * cases, x)
        # The real Nyquist cosine is zero at both frozen probes and one at origin.
        values = np.stack((mean, nyquist * float(name == "centre"),
                           (amplitude * np.exp(1j * k * (x - obs.LAUNCH))).real))
        eta, q, p = values.T
        directional = q / np.array([1., nyquist_speed, speed])
        expected = (eta, q, p, (eta + directional) / 2, (eta - directional) / 2)
        for i, label in enumerate(("mean", "nyquist", "off_support")):
            checks[f"direct_{label}_{name}"] = all(
                abs(row[field][i] - value[i]) <= LIMIT
                for field, value in zip(s.FIELDS, expected, strict=True)
            )
    # Interpret a half-cell shift of the same harmonic as wrong-origin evidence.
    shifted = obs.A * (amplitude[:, None] * np.exp(-1j * k * obs.H / 2) * average).real[None]
    normal = obs.A * harmonic[None]
    _, right, _ = obs.observe(normal)
    _, wrong, _ = obs.observe(shifted)
    checks["half_cell_shift"] = all(
        refused(lambda: compare_histories(a, b, "half-cell sentinel"))
        for a, b in ((wrong, right), (
            {name: replay.points(shifted, x) for name, x in replay.PROBES.items()}, right
        ))
    )
    return checks


def signal_controls():
    target, direct = s.reference_histories(), replay.airy()
    compare_histories(target, direct, "independent Airy reference", FIRST)
    clean, _, _ = score_histories(target, direct, target, direct)
    checks = {"history_clean": all(row["passed"] and row["lag_steps"] == 0 for row in clean.values())}
    base = target["near"]
    steps = round(8 * 2 * np.pi / s.ref.frequency(s.ref.SHORT))
    delayed = np.r_[np.zeros(steps), base["right"][:-steps]]
    q = np.full_like(base["q"], .15)  # Its only spatial mode is the mean, for which c = 1.
    long_wave = s.ref.probes(s.ref.band(False), s.ref.DISTANCES["near"])
    long_eta, long_q, long_p = long_wave
    variants = {
        "delayed_arrival": ({**base, "right": delayed}, "lag"),
        "missing_short_band": ({**base, "eta": long_eta, "q": long_q, "right": long_eta, "p": long_p},
                               "elevation_history"),
        "hydrostatic_pressure": ({**base, "p": base["eta"]}, "pressure_rms"),
        "constant_discharge": ({**base, "q": q, "right": (base["eta"] + q) / 2,
                                "left": (base["eta"] - q) / 2}, "left"),
        "injected_left": ({**base, "left": np.full_like(base["left"], .031)}, "left"),
    }
    for name, (fault, gate) in variants.items():
        result = s.passage("near", fault, base)
        compare_scores(result, replay.passage("near", fault, direct["near"]), name)
        checks[name] = not result["gates"][gate]
    impulse = np.zeros_like(base["right"])
    impulse[416] = -2
    ideal = {**dict.fromkeys(("eta", "q", "p", "right"), impulse), "left": np.zeros_like(impulse)}
    for label, wrong, status in (
        ("zero", impulse * 0, "zero_series"),
        ("tie", np.roll(impulse, -5) + np.roll(impulse, 5), "tied_maximum"),
        ("low_end", np.roll(impulse, -416), "endpoint"),
        ("high_end", np.roll(impulse, 416), "endpoint"),
    ):
        altered = {**ideal, "right": wrong}
        result = s.passage("near", altered, ideal)
        compare_scores(result, replay.passage("near", altered, ideal), label)
        checks[f"direct_lag_{label}"] = result["lag_status"] == status and not result["gates"]["lag"]
    return checks


def input_controls():
    bad_times = TIMES.copy()
    bad_times[-2] = bad_times[-1]
    bad = np.zeros((2, 3, obs.N))
    bad[-1, -1, 21] = np.nan
    with tempfile.TemporaryDirectory() as folder:
        trace = Path(folder) / "short.bin"
        trace.write_bytes(b"short")
        truncated = refused(lambda: read_trace(trace))
    conditions = (None, False, np.bool_(False), "0", 0j, np.nan, np.inf, -.1, np.timedelta64(0, "s"))
    return {
        "truncated": truncated,
        "timestamp": refused(lambda: check_times(bad_times)),
        "nonfinite_native_fft": refused(lambda: obs.observe(bad)),
        "nonfinite_native_direct": refused(lambda: replay.points(bad, 100.)),
        "invalid_current": all(refused(lambda: validate_conditions(v, 0.)) for v in conditions),
        "invalid_shear": all(refused(lambda: validate_conditions(0., v)) for v in conditions),
    }


@cache
def _control_results():
    reference = s.REFERENCE.read_bytes()
    frozen_controls = CONTROL_RECORD.read_bytes()
    require(sha256(reference).hexdigest() == s.REFERENCE_HASH, "unexpected Q12-S reference digest")
    require(sha256(frozen_controls).hexdigest() == CONTROL_HASH, "unexpected Q12-S controls digest")
    verified_reference, scorer_controls = s.ref.report(), spacing_controls.report()
    checks = {
        "q12s_eligibility": verified_reference["status"] == "eligible"
        and same_record(verified_reference, json.loads(reference)),
        "q12s_scorer_controls": scorer_controls["status"] == "verified"
        and same_record(scorer_controls, json.loads(frozen_controls)),
        **{f"fft_{k}": v for k, v in obs.controls().items()},
        **direct_observation_controls(),
        **signal_controls(),
        **input_controls(),
    }
    if __package__:
        from .mixed_uniform import modal_fault_controls
    else:
        from mixed_uniform import modal_fault_controls
    checks.update(modal_fault_controls())
    return tuple((name, bool(passed)) for name, passed in checks.items())


def controls():
    """Reproduce the pinned eligibility and adverse checks without reading candidate output."""
    return dict(_control_results())


def require_controls():
    failures = [name for name, passed in controls().items() if not passed]
    require(not failures, f"preflight controls failed: {failures}")


def serial_histories(histories):
    return {name: {field: values.tolist() for field, values in row.items()}
            for name, row in histories.items()}


def score(output: Path, history_path: Path, *, current=0., shear=0.) -> dict:
    """Archive full histories and score the native payload after external numerical verification."""
    validate_conditions(current, shear)
    require_controls()
    require(not history_path.exists(), "history destination must be fresh")
    actual, direct, observation_errors, spectral = observations(read_trace(output))
    measured = {name: {field: values[FIRST:] for field, values in row.items()}
                for name, row in actual.items()}
    independent = {name: {field: values[FIRST:] for field, values in row.items()}
                   for name, row in direct.items()}
    require(np.array_equal(TIMES[FIRST:], replay.TIMES), "independent score times differ")
    require(obs.PROBES == replay.PROBES, "independent score positions differ")
    target, direct_target = s.reference_histories(), replay.airy()
    reference_errors = compare_histories(target, direct_target, "independent Airy reference", FIRST)
    results, direct_results, score_errors = score_histories(measured, independent, target, direct_target)
    record = {
        "native_sha256": digest(output),
        "reference_sha256": s.REFERENCE_HASH,
        "scorer_controls_sha256": CONTROL_HASH,
        "probes_m": dict(obs.PROBES),
        "current_m_per_s": 0.,
        "shear": 0.,
        "single_band_scales": dict.fromkeys(s.FIELDS, obs.A),
        "first_scored_save": FIRST,
        "times_s": TIMES.tolist(),
        "native": serial_histories(actual),
        "direct_fourier": serial_histories(direct),
        "reference": serial_histories(target),
        "direct_reference": serial_histories(direct_target),
    }
    with history_path.open("x", encoding="utf-8") as file:
        json.dump(record, file, allow_nan=False, sort_keys=True, indent=2)
        file.write("\n")
    return {
        **{k: record[k] for k in ("native_sha256", "reference_sha256", "scorer_controls_sha256", "probes_m")},
        "history_sha256": digest(history_path),
        "scored_window_s": [float(TIMES[FIRST]), float(TIMES[-1])],
        "scored_samples": SAVES - FIRST,
        "probes": results,
        "replay_probes": direct_results,
        "eligible": all(result["passed"] for result in results.values()),
        "observation_errors": observation_errors,
        "reference_errors": reference_errors,
        "score_errors": score_errors,
        "spectral_maxima": spectral,
    }


def verify_uniform(case: str, output: Path, audit: Path, *, history_path: Path | None = None) -> dict:
    """Verify a uniform mixed-solver control and retain the same history record as score()."""
    if __package__:
        from .mixed_uniform import verify
    else:
        from mixed_uniform import verify
    return verify(case, output, audit, history_path=history_path)
