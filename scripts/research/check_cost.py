"""Verify a uniform cost trace against the frozen Q12-R trajectories and science gates."""

from functools import cache
from hashlib import sha256
import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

from check_reduced import independent
from measure_challenge import SCALES, binary, consistent, discrepancies
from measure_reduced import CONTROLS, PACKETS, REPORTS
from measure_region import failures
from reduced_motion import motion
from uniform_packet import replay

FIELDS = ("eta", "q", "p")
LIMIT = 1e-10
BLOCK_ROWS = 64
DTYPE = np.dtype("<f8")
KINDS = (*CONTROLS, "reduced")
HISTORICAL = {"lower": ("packet", "eligible_for_transition_study"),
              "higher": ("detail", "qualifying_uniform_degrees")}


@cache
def _report(name):
    return json.loads((REPORTS / f"{name}.json").read_bytes())


@cache
def _frozen_runs():
    report = _report("reduced-results")
    for name in ("reduced_motion", "check_reduced", "measure_reduced", "measure_region"):
        if sha256((HERE / f"{name}.py").read_bytes()).hexdigest() != report["sha256"][name]:
            raise ValueError(f"Changed frozen Q12-R source: {name}")
    runs = {(r["packet"], r["geometry"], r["kind"]): r for r in report["runs"]}
    expected = {(packet, geometry, kind) for packet in PACKETS for geometry in ("O", "W") for kind in KINDS}
    if len(runs) != len(report["runs"]) or runs.keys() != expected:
        raise ValueError("Incomplete Q12-R runs")
    return runs


@cache
def _reference_is_eligible(packet):
    reference, _ = PACKETS[packet]
    result = reference.self_check()
    if packet == "original":
        archived = _report("patch-controls")["checks"]["patch_reference"]
        frozen = archived["result"]
        eligible = archived["passed"] and result["accepted"]
    else:
        name = HISTORICAL[packet][0] if packet in HISTORICAL else packet
        frozen = _report(f"{name}-reference")
        eligible = result["eligible"] and result["status"] == "eligible"
    if not eligible or result != frozen:
        raise ValueError(f"Changed or inconclusive reference eligibility: {packet}")
    return True


def _check_size(actual, shape):
    size = int(np.prod(shape)) * DTYPE.itemsize
    if actual != size:
        raise ValueError(f"Trace size must be {size} bytes for shape {shape}, got {actual}")


def _native_fields(rows, cells):
    return {key: rows[:, 1+i*cells:1+(i+1)*cells] for i, key in enumerate(FIELDS)}


def _check_block(rows, time, target, cells, first_row):
    if not np.isfinite(rows).all():
        raise ValueError(f"Nonfinite trace at saved rows starting at {first_row}")
    if not np.array_equal(rows[:, 0], time):
        raise ValueError(f"Saved times disagree at rows starting at {first_row}")
    maxima = {}
    for key, values in _native_fields(rows, cells).items():
        with np.errstate(over="ignore"):
            maximum = float(np.max(np.abs(values - target[key])) / SCALES[key])
        if not maximum <= LIMIT:
            raise ValueError(f"Native {key} mismatch after row {first_row}: scaled error {maximum:.17g}")
        maxima[key] = maximum
    return maxima


def _must_reject(action, message):
    try:
        action()
    except ValueError as exc:
        if not str(exc).startswith(message):
            raise
        return True
    raise ValueError(f"Corruption control escaped {message}")


def _corruption_checks(rows, time, target, cells, positions, dx):
    # Use copies of the final native rows so the archive stays read-only.
    first = len(time) - 2
    tail = rows[first:]
    expected = {key: field[first:] for key, field in target.items()}

    def reject(row, column, delta, message):
        corrupted = tail.copy()
        corrupted[row, column] += delta
        return _must_reject(lambda: _check_block(corrupted, time[first:], expected, cells, first), message)

    down_cell = round(max(positions) / dx)
    pressure_column = 1 + 2 * cells + down_cell
    # The first eta cell is outside both two-cell probe stencils.
    shape = rows.shape
    return {
        "last_pressure": reject(-1, pressure_column, 1e-6 * SCALES["p"], "Native p mismatch"),
        "last_time": reject(-1, 0, (time[-1] - time[-2]) / 2, "Saved times disagree"),
        "truncation": _must_reject(lambda: _check_size(rows.nbytes - DTYPE.itemsize, shape), "Trace size"),
        "late_off_probe_cell": reject(-2, 1, 1e-6 * SCALES["eta"], "Native eta mismatch"),
        "nonfinite": reject(-1, 1 + cells, np.nan, "Nonfinite trace"),
    }


def _observations(packet, geometry, time, fields):
    reference, scorer = PACKETS[packet]
    pressure = fields["p"]
    if packet == "original":
        pressure = np.column_stack([reference.probe(pressure, x) for x in reference.PROBES])
    return scorer.observed_from_native(geometry, fields["eta"], fields["q"], pressure, time=time)


def _score_observations(packet, geometry, observed):
    reference, scorer = PACKETS[packet]
    return scorer._score(geometry, observed, reference.probe_reference(geometry))


def _gate_decisions(signal):
    passage_keys = ("name", "direction", "probe", "window_s", "samples", "gates", "passed")
    reflection_keys = ("direction", "probe", "window_s", "passed")
    return {
        "geometry": signal["geometry"],
        "passed": signal["passed"],
        "status": signal.get("status"),
        "passages": [
            {**{key: p[key] for key in passage_keys}, "travel_status": p["directional_eta"]["status"]}
            for p in signal["passages"]
        ],
        "spurious_reflection": {key: signal["spurious_reflection"][key] for key in reflection_keys},
    }


def _same_gates(signal, expected):
    if _gate_decisions(signal) != _gate_decisions(expected):
        raise ValueError(f"Signal gate decisions differ: {failures(signal)} versus {failures(expected)}")


def _historical_regression(packet, geometry, kind, observed, signal):
    if kind not in CONTROLS or packet == "crossing":
        return None
    degree = CONTROLS[kind]
    if packet in HISTORICAL:
        name, eligibility_key = HISTORICAL[packet]
        legacy = _report(f"{name}-results")
        runs = [r for r in legacy["runs"] if r["degree"] == degree]
        match, = [r for r in runs if r["signal"]["geometry"] == geometry]
        _same_gates(signal, match["signal"])
        eligible = degree in legacy[eligibility_key]
        expected = _report("reduced-results")["signals_passed"][kind][packet]
        if not legacy["preflight_passed"] or eligible != expected:
            raise ValueError(f"Historical qualification disagreement on {packet}")
        return {"prior_gate_decisions_match": True, "prior_eligible": eligible}

    name = f"odd-{degree}"
    prior = replay(geometry, name, shear=0)
    expected = {key: np.column_stack([prior[p][key] for p in ("U", "D")]) for key in SCALES}
    expected["time"] = PACKETS[packet][0].times(geometry)
    maxima = discrepancies(observed, expected)
    if not consistent(maxima) or not np.array_equal(observed["time"], expected["time"]):
        raise ValueError(f"Original U4 diagnostic history mismatch: {maxima}")
    _same_gates(signal, _score_observations(packet, geometry, expected))
    archived = _report("uniform-packet")["relative_l2"][geometry][name]["full"]
    passages = PACKETS[packet][0].PASSAGES[:2 if geometry == "O" else 4]
    history_error = max(abs(p[field]["relative_l2"] - archived[spec[0]][key])
                        for spec, p in zip(passages, signal["passages"], strict=True)
                        for field, key in (("directional_eta", "directional_eta"), ("raw_p", "pressure")))
    if not history_error <= LIMIT:
        raise ValueError(f"Original U4 diagnostic score mismatch: {history_error:.17g}")
    return {"prior_gate_decisions_match": True, "probe_scaled_errors": maxima,
            "max_history_score_error": history_error}


def verify_trace(path: Path, packet: str, geometry: str, kind: str) -> dict:
    """Check every save and return evidence. A valid trace may fail the frozen science gates."""
    if packet not in PACKETS or geometry not in ("O", "W") or kind not in KINDS:
        raise ValueError(f"Unknown configuration: {packet!r}, {geometry!r}, {kind!r}")
    runs = _frozen_runs()
    frozen = runs[packet, geometry, kind]
    reference, _ = PACKETS[packet]
    time, grid = reference.times(geometry), reference.grid(geometry)
    cells = len(grid)
    shape = (len(time), 1 + len(FIELDS) * cells)
    path = Path(path)
    if not path.is_file():
        raise ValueError(f"Trace file missing or invalid: {path}")
    _check_size(path.stat().st_size, shape)
    rows = np.memmap(path, dtype=DTYPE, shape=shape, mode="r")

    ref_time, *ref_fields = motion(packet, geometry, kind, shear=0)
    target = dict(zip(FIELDS, ref_fields, strict=True))
    digests = {key: sha256(binary(field)).hexdigest() for key, field in target.items()}
    if not np.array_equal(time, ref_time) or frozen["native_shape"] != [len(time), cells]:
        raise ValueError("Frozen native shape or saved times changed")
    if digests != frozen["native_sha256"]:
        raise ValueError("Frozen Q12-R native field digests changed")

    maxima = dict.fromkeys(FIELDS, 0.0)
    checksum = sha256()
    for start in range(0, len(time), BLOCK_ROWS):
        block = slice(start, start + BLOCK_ROWS)
        expected = {key: field[block] for key, field in target.items()}
        errors = _check_block(rows[block], time[block], expected, cells, start)
        maxima = {key: max(maxima[key], errors[key]) for key in FIELDS}
        checksum.update(binary(rows[block]))
    positions = reference.PROBES.values() if isinstance(reference.PROBES, dict) else reference.PROBES
    adverse = _corruption_checks(rows, time, target, cells, positions, reference.DX)
    del target, ref_fields

    fields = _native_fields(rows, cells)
    initial = reference.fields(grid, time[:1], geometry)
    launch = {key: float(np.max(np.abs(fields[key][0] - initial[key][0])) / SCALES[key])
              for key in ("eta", "q")}
    if not max(launch.values()) <= LIMIT:
        raise ValueError(f"Full-grid launch disagrees: {launch}")

    reference_eligible = _reference_is_eligible(packet)
    observed = _observations(packet, geometry, rows[:, 0], fields)
    direct = independent(packet, geometry, kind)
    probe_errors = discrepancies(observed, direct)
    if not consistent(probe_errors) or not np.array_equal(observed["time"], direct["time"]):
        raise ValueError(f"Independent probe mismatch: {probe_errors}")
    signal = _score_observations(packet, geometry, observed)
    _same_gates(signal, frozen["signal"])
    failed = failures(signal)
    if failed != frozen["failed_gates"]:
        raise ValueError(f"Q12-R missed gate list changed: {failed}")
    other = runs[packet, "W" if geometry == "O" else "O", kind]
    eligible = signal["passed"] and other["signal"]["passed"]
    if eligible != _report("reduced-results")["signals_passed"][kind][packet]:
        raise ValueError("Q12-R qualification across both geometries disagrees")
    history = _historical_regression(packet, geometry, kind, observed, signal)
    return {
        "passed": bool(signal["passed"]), "failed_gates": failed,
        "gate_decisions": _gate_decisions(signal),
        "reference_eligible": reference_eligible, "frozen_packet_eligible": bool(eligible),
        "native_shape": [len(time), cells], "trace_sha256": checksum.hexdigest(),
        "reference_native_sha256": digests, "native_scaled_errors": maxima,
        "launch_scaled_errors": launch, "independent_scaled_errors": probe_errors,
        "historical_regression": history, "corruption_rejected": adverse,
    }
