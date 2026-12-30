"""Score saved CPU and candidate trajectories in SI units, in southwest row order."""

import math

import numpy as np


FIELDS = ("h", "qx", "qy")
STEP_CASES = {"a02", "a03", "a09-x", "a09-y", "high-lake"}
LAKES = {"a02", "high-lake"}
CLOSED_CASES = LAKES | {"a03", "r02-x", "r02-y", "l01-stoker-x", "l01-stoker-y",
                        "l01-ritter-x", "l01-ritter-y", "l02-planar", "l02-radial"}
FLUXES = ("inflow_m3", "outflow_m3", "backflow_m3")
WARNINGS = ("first_backflow_s", "first_approximate_outflow_s")
LIMITS = ("mean", "maximum", "depth_cap_m", "lake_speed_m_s", "volume", "clock")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def number(value, name):
    require(type(value) in (float, int) and math.isfinite(value) and value >= 0,
            f"Expected a finite nonnegative number for {name}")
    return float(value)


def metadata(data, frames):
    require(isinstance(data, dict), "Missing trajectory metadata")
    for name in ("nx", "ny", "steps"):
        require(type(data.get(name)) is int and data[name] > 0, f"Expected a positive integer for {name}")
    for name in ("dx", "gravity", "dry_depth"):
        value = number(data.get(name), name)
        require(value > 0 or name == "dry_depth", f"Expected a positive {name}")
    times = data.get("times")
    require(isinstance(times, list) and len(times) == frames and frames >= 2, "Invalid times or frame count")
    for t in times:
        number(t, "elapsed time")
    require(times[0] == 0 and all(a < b for a, b in zip(times, times[1:])),
            "Times must start at zero and increase strictly")
    require("balance" in data, "Missing balance metadata")
    balance = data["balance"]
    if balance is not None:
        require(isinstance(balance, dict), "Invalid balance metadata")
        for name in FLUXES:
            number(balance.get(name), name)
        for name in WARNINGS:
            require(name in balance, f"Missing warning observation {name}")
            if balance[name] is not None:
                require(number(balance[name], name) <= times[-1], f"{name} outside the observation period")


class Score:
    """Track the worst observation and test every frame against its own threshold."""

    def __init__(self):
        self.gates = {}
        self.metrics = {}

    def record(self, name, value, limit, unit, **location):
        value, limit = float(value), float(limit)
        require(math.isfinite(value) and math.isfinite(limit), f"Overflow computing {name}")
        self.gates[name] = self.gates.get(name, True) and value <= limit
        if name not in self.metrics or value > self.metrics[name]["value"]:
            self.metrics[name] = dict(value=value, threshold=limit, unit=unit, **location)

    def peak(self, name, field, limit, unit, **location):
        y, x = np.unravel_index(field.argmax(), field.shape)
        self.record(name, field[y, x], limit, unit, cell={"x": int(x), "y": int(y)}, **location)


def check_balance(score, reference, candidate, volumes, limits, duration):
    scales = {}
    for label, item, (initial, final) in zip(("reference", "candidate"), (reference, candidate), volumes):
        inflow, outflow = item["inflow_m3"], item["outflow_m3"]
        scale = max(initial, final, inflow, outflow)
        scales[label] = scale
        residual = abs(final - initial - inflow + outflow)
        score.record(f"{label}_balance_residual", residual, limits["volume"] * scale, "m3",
                     volume_scale_m3=scale)
    for name in FLUXES:
        error = abs(reference[name] - candidate[name])
        score.record(name, error, limits["volume"] * scales["reference"], "m3",
                     reference=reference[name], candidate=candidate[name])
    for name in WARNINGS:
        cpu, target = reference[name], candidate[name]
        threshold = limits["clock"] * duration
        observed = cpu is not None and target is not None
        delta = abs(cpu - target) if observed else None
        score.gates[name] = delta <= threshold if observed else cpu is target
        score.metrics[name] = dict(reference=cpu, candidate=target, value=delta,
                                   threshold=threshold, unit="s")


def check_clock(score, key, meta, trial, limits):
    step_case = key in STEP_CASES
    cpu_steps, target_steps = meta["steps"], trial["steps"]
    if step_case:
        accepted = len(meta["times"]) - 1
        score.gates["steps"] = cpu_steps == target_steps == accepted
    # Ratio is relative to CPU elapsed time at each step. For scheduled outputs the
    # tolerance is exactly zero, including the final tick.
    for i, (cpu, target) in enumerate(zip(meta["times"], trial["times"])):
        delta = abs(cpu - target)
        if step_case and cpu > 0:
            score.record("clock_relative", delta / cpu, limits["clock"], "1", frame=i,
                         error_s=delta, threshold_s=limits["clock"] * cpu)
        else:
            score.record("clock_exact", delta, 0, "s", frame=i)


def physical_checks(score, frame, dry, label, i):
    h, qx, qy = frame
    finite = np.isfinite(frame).all(axis=0)
    score.peak("nonfinite_cells", ~finite, 0, "indicator", source=label, frame=i)
    if not finite.all():
        return False
    score.peak("negative_depth", np.maximum(-h, 0), 0, "m", source=label, frame=i)
    inactive = (h <= dry) & ((qx != 0) | (qy != 0))
    score.peak("inactive_discharge", inactive, 0, "indicator", source=label, frame=i)
    return score.gates["negative_depth"]


def still_lake(score, state, initial, initial_dry, dry, limits, source, i):
    h, qx, qy = state
    wet = h > dry
    where = dict(frame=i, source=source)
    score.peak("lake_mask_change", wet == initial_dry, 0, "indicator", **where)
    changes = np.where(wet & ~initial_dry, np.abs(h - initial), 0)
    score.peak("lake_depth_change", changes, limits["depth_cap_m"], "m", **where)
    speed = np.zeros_like(h)
    np.divide(np.hypot(qx, qy), h, out=speed, where=wet)
    score.peak("lake_speed", speed, limits["lake_speed_m_s"], "m/s", **where)


def compare(key: str, reference, candidate, meta: dict, trial: dict, limits: dict) -> dict:
    """Compare two float64 arrays of shape (frames, 3, ny, nx), including the initial state.

    Incompatible schemas, unrepresentable scales and invalid metadata raise ValueError.
    Nonfinite fields and negative depths return a failed verdict at their first offending frame.
    Closed cases use a null balance or an explicit zero boundary balance.
    """
    require(isinstance(key, str) and key, "Missing case key")
    require(isinstance(limits, dict), "Missing comparison limits")
    limits = {name: number(limits.get(name), name) for name in LIMITS}
    for array in (reference, candidate):
        require(isinstance(array, np.ndarray) and array.ndim == 4 and array.dtype == np.float64,
                "Expected a four-dimensional float64 array")
    frames = len(reference)
    for data in (meta, trial):
        metadata(data, frames)
    for name in ("nx", "ny", "dx", "gravity", "dry_depth"):
        require(meta[name] == trial[name], f"Incompatible {name}")
    shape = (frames, 3, meta["ny"], meta["nx"])
    require(reference.shape == candidate.shape == shape, "Incompatible field shapes")
    balances = (meta["balance"], trial["balance"])
    if key in CLOSED_CASES:
        for balance in balances:
            if balance is not None:
                require(all(balance[k] == 0 for k in FLUXES) and all(balance[k] is None for k in WARNINGS),
                        "Closed case declares nonzero boundary activity")
        closed = True
    else:
        require(all(item is not None for item in balances), "An open case requires both boundary balances")
        closed = False

    score = Score()
    check_clock(score, key, meta, trial, limits)
    result = dict(case=key, gates=score.gates, metrics=score.metrics, limits=limits,
                  steps={"reference": meta["steps"], "candidate": trial["steps"]},
                  dry_mask_disagreements=0, passed=False)
    area = meta["dx"] * meta["dx"]
    dry = meta["dry_depth"]
    for i in range(frames):
        cpu, target = reference[i], candidate[i]
        for frame, label in ((cpu, "reference"), (target, "candidate")):
            if not physical_checks(score, frame, dry, label, i):
                return result
        if i == 0:
            height = float(cpu[0].max())
            discharge = height * math.sqrt(meta["gravity"] * height)
            require(math.isfinite(discharge), "Nonfinite discharge scale")
            result["scales"] = dict(depth_m=height, discharge_m2_s=discharge)
            initial_dry = cpu[0] <= dry

        for j, name in enumerate(FIELDS):
            scale, unit = (height, "m") if j == 0 else (discharge, "m2/s")
            error = np.abs(cpu[j] - target[j])
            maximum = limits["maximum"] * scale
            if j == 0:
                maximum = min(maximum, limits["depth_cap_m"])
            score.record(name + "_mean", error.mean(), limits["mean"] * scale, unit, frame=i)
            score.peak(name + "_maximum", error, maximum, unit, frame=i)

        h, other = cpu[0], target[0]
        mismatch = (h <= dry) != (other <= dry)
        result["dry_mask_disagreements"] += int(mismatch.sum())
        severity = np.where(mismatch, np.maximum(h, other), 0)
        score.peak("dry_mask_disagreement_depth", severity, 2 * dry, "m", frame=i)

        volumes = (float(h.sum()) * area, float(other.sum()) * area)
        if i == 0:
            initials = volumes
        volume_scale = max(initials[0], volumes[0])
        require(math.isfinite(volume_scale), "Invalid CPU volume scale")
        error_m3 = abs(volumes[0] - volumes[1])
        if volume_scale:
            score.record("volume_difference", error_m3 / volume_scale, limits["volume"], "1", frame=i,
                         error_m3=error_m3, volume_scale_m3=volume_scale)
        else:
            score.record("empty_volume_difference", error_m3, 0, "m3", frame=i)
        for k, (label, array) in enumerate((("reference", reference), ("candidate", candidate))):
            if key in LAKES:
                still_lake(score, array[i], array[0, 0], initial_dry, dry, limits, label, i)
            if closed:
                drift = abs(volumes[k] - initials[k])
                score.record(label + "_volume_drift", drift, limits["volume"] * initials[k], "m3", frame=i)

    if not closed:
        check_balance(score, *balances, zip(initials, volumes), limits, meta["times"][-1])
    result["passed"] = all(score.gates.values())
    return result
