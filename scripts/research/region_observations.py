"""Audit continuous native blocks and reduce to the frozen higher-band observations."""

from hashlib import sha256
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from check_region import Checker
import detail_reference as ref
from detail_scoring import observed_from_native, score_native
from detail_motion import motion
from measure_challenge import SCALES, consistent, discrepancies
from measure_detail import archive


LAYOUTS = {"cubic": None, "quintic": None, "east": (26, 46), "west": (22, 42)}
LIMIT = 1e-10
NAMES = ("eta", "psi", "pressure", "bed")


def degree_map(n, layout):
    region = LAYOUTS[layout]
    degrees = np.full(n + 1, 5 if layout == "quintic" else 3, dtype=int)
    if region:
        x = np.arange(n + 1) * ref.DX
        degrees[(x > region[0]) & (x < region[1])] = 5
    return degrees


def validate(block, start, end, degrees, periodic, previous):
    if set(block) != {*NAMES, "first_step"} or type(block["first_step"]) is not int:
        raise ValueError("Invalid trace header")
    if block["first_step"] != start:
        raise ValueError("Discontinuous step sequence")
    n = len(degrees) - 1
    if not isinstance(block["eta"], np.ndarray):
        raise ValueError("Missing surface history")
    steps = len(block["eta"]) - 1
    if not 0 < steps <= 64 or steps % 4 or start + steps > end:
        raise ValueError("Invalid block length")
    shapes = {
        "eta": (steps + 1, n), "psi": (steps + 1, n + 1, 3),
        "pressure": (steps, n, 4), "bed": (steps // 4 + 1, n),
    }
    for key, shape in shapes.items():
        data = block[key]
        if (not isinstance(data, np.ndarray) or data.shape != shape or data.dtype != np.float64
                or not data.flags.c_contiguous or not np.isfinite(data).all()):
            raise ValueError(f"Bad native field {key}")
        if key in previous and not np.array_equal(data[0], previous[key]):
            raise ValueError(f"Changed shared endpoint in {key}")
    faces = block["psi"]
    if np.any(faces[:, degrees == 3, 2]):
        raise ValueError("Quintic coefficient on a cubic face")
    if periodic:
        if not np.array_equal(faces[:, 0], faces[:, -1]):
            raise ValueError("Open periodic seam")
    elif np.any(faces[:, (0, -1)]):
        raise ValueError("Nonzero wall profile")
    return steps


def reject_bad_blocks():
    n = 12
    deg = np.full(n + 1, 3)
    block = {"first_step": 0, "eta": np.zeros((5, n)), "psi": np.zeros((5, n + 1, 3)),
             "pressure": np.zeros((4, n, 4)), "bed": np.zeros((2, n))}
    faults = {}
    for key, index, value, periodic in (
        ("psi", (2, 1, 2), 1.0, False),
        ("psi", (2, 0, 0), 1.0, False),
        ("psi", (2, -1, 0), 1.0, True),
        ("eta", (2, 0), np.nan, True),
        ("pressure", (3, 9, 0), np.inf, True),
        ("bed", (0, 4), 1.0, True),
    ):
        changed = block[key].copy()
        changed[index] = value
        try:
            validate({**block, key: changed}, 0, 4, deg, periodic, {"bed": block["bed"][0]})
        except ValueError as exc:
            faults[str(exc)] = True
        else:
            raise ValueError(f"Missed altered {key}")
    for change in ({"first_step": 4}, {"psi": block["psi"][:, :-1]}):
        try:
            validate({**block, **change}, 0, 4, deg, True, {})
        except ValueError as exc:
            faults[str(exc)] = True
        else:
            raise ValueError("Missed altered trace layout")
    validate(block, 0, 4, deg, False, {})
    validate(block, 0, 4, deg, True, {})
    return faults


def require_scaled_close(name, observed, target, scale):
    error = float(np.max(np.abs(observed - target)) / scale)
    if not error <= LIMIT:
        raise ValueError(f"{name} error {error}")
    return error


def launch(geometry, eta, psi):
    cells = ref.grid(geometry)
    expected = ref.fields(cells, [0], geometry)
    k, omega, weights = ref.spectrum()
    half = k * ref.DX / 2
    amplitude = weights * omega / k * np.tan(half) / half
    x = np.arange(cells.size + 1) * ref.DX
    values = np.cos(np.outer(x - ref.LAUNCH_X, k))
    if geometry == "W":
        values -= np.cos(np.outer(-x - ref.LAUNCH_X, k))
    q_face = psi[:, 0]
    q_cell = (q_face[:-1] + q_face[1:]) / 2
    return {
        "eta": require_scaled_close("launch eta", eta, expected["eta"][0], ref.A),
        "Q": require_scaled_close("launch Q", q_face, values @ amplitude, SCALES["q"]),
        "q": require_scaled_close("launch q", q_cell, expected["q"][0], SCALES["q"]),
    }


def reduce_blocks(blocks, geometry, layout):
    times = ref.times(geometry)
    n = len(ref.grid(geometry))
    degrees = degree_map(n, layout)
    checker = Checker(n, geometry == "O", degrees)
    hashes = {key: sha256() for key in NAMES}
    eta, q, bed = (np.empty((len(times), n)) for _ in range(3))
    total = (len(times) - 1) * 4
    start, previous = 0, {}
    for block in blocks:
        steps = validate(block, start, total, degrees, geometry == "O", previous)
        if start == 0:
            initial = launch(geometry, block["eta"][0], block["psi"][0])
        for key in NAMES:
            skip = int(start > 0 and key != "pressure")
            values = np.asarray(block[key][skip:], dtype="<f8")
            hashes[key].update(memoryview(values).cast("B"))
        previous = {key: block[key][-1].copy() for key in ("eta", "psi", "bed")}
        rows = slice(start // 4, (start + steps) // 4 + 1)
        eta[rows] = block["eta"][::4]
        face = block["psi"][::4, :, 0]
        q[rows] = (face[:, :-1] + face[:, 1:]) / 2
        bed[rows] = block["bed"]
        checker.check(block)
        start += steps
    if start != total:
        raise ValueError("Incomplete trajectory")
    checks = checker.report()
    if not checks["passed"] or checks["steps"] != total or checks["saves"] != len(times):
        raise ValueError(f"Inconclusive native traces {geometry} {layout}: {checks}")
    return (eta, q, bed), {
        "geometry": geometry, "layout": layout, "initial_scaled_errors": initial,
        "native_sha256": {key: digest.hexdigest() for key, digest in hashes.items()},
        "verification": checks,
    }


def uniform_checks(geometry, layout, fields, probes):
    degree = {"cubic": 3, "quintic": 5}[layout]
    time, *truth = motion(geometry, degree, shear=0)
    errors = {
        name: require_scaled_close(name, field, target, SCALES[name])
        for name, field, target in zip(("eta", "q", "p"), fields, truth, strict=True)
    }
    direct = observed_from_native(geometry, *truth, time=time)
    probe_errors = discrepancies(probes, direct)
    if not consistent(probe_errors):
        raise ValueError("Uniform probe mismatch")
    return {"field_errors": errors, "probe_errors_U_D": probe_errors}


def analyse(blocks, geometry, layout, root):
    fields, result = reduce_blocks(blocks, geometry, layout)
    time = ref.times(geometry)
    probes = observed_from_native(geometry, *fields, time=time)
    if not LAYOUTS[layout]:
        result["uniform"] = uniform_checks(geometry, layout, fields, probes)
    result["probe_sha256"] = archive(
        root / f"{geometry}-{layout}.bin", [time, *(probes[name] for name in SCALES)]
    )
    result["signal"] = score_native(geometry, *fields, time=time)
    if result["signal"]["status"] not in ("passed", "failed"):
        raise ValueError("Inconclusive higher-band scorer")
    return result
