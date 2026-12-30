"""Small-trace fault injection for the independent Q12-N checker."""

from pathlib import Path
from shutil import copyfile, copytree
from tempfile import TemporaryDirectory

import numpy as np

from mixed_audit import AuditError, F64, LIMIT, _layout, verify


DELTA = 1e-6


def _change(path, shape, index, value, *, replace=False):
    data = np.memmap(path, mode="r+", dtype=F64, shape=shape)
    if replace:
        data[index] = value
    else:
        data[index] += value
    data.flush()


def controls(case: str, output: Path, audit: Path) -> dict:
    """Verify a clean small trace and require named rejection of each separate fault."""
    n, steps, mask = _layout(case)
    if n != 12:
        raise ValueError("Fault injection uses only 12-cell controls")
    clean = verify(case, output, audit)
    outcomes = {}

    def reject(name, edit, expected, *, metric=None, cell=None, face=None, stages=()):
        with TemporaryDirectory(prefix="mixed-audit-") as directory:
            root = Path(directory)
            trial = root / "native.bin"
            copied = root / "audit"
            copyfile(output, trial)
            copytree(audit, copied)
            edit(trial, copied)
            try:
                verify(case, trial, copied)
            except AuditError as exc:
                if exc.check != expected:
                    raise RuntimeError(f"{name}: expected {expected}, observed {exc}") from exc
                record = {"check": exc.check, "detail": str(exc)}
                if metric is not None:
                    local = exc.report
                    if cell is not None:
                        local = next(t for t in local["transitions"] if t["mixed_cell"] == cell)
                    if face is not None:
                        local = next(t for t in local["test_faces"] if t["face"] == face)
                    maximum = local["maxima"][metric]
                    indices = local["worst_indices"][metric]
                    if maximum is None or maximum <= LIMIT or (stages and indices[0] not in stages):
                        raise RuntimeError(f"{name}: no expected local {metric} violation") from exc
                    record.update(metric=metric, maximum=maximum, worst_indices=indices)
                outcomes[name] = record
            else:
                raise RuntimeError(f"{name}: accepted corrupted evidence")

    psi_shape = (steps + 1, n + 1, 2)
    eta_shape = (steps + 1, n)
    pressure_shape = (steps, n, 3)
    native_shape = (steps // 4 + 1, 1 + 3 * n)

    for transition in clean["transitions"]:
        cell = transition["mixed_cell"]
        face = cell if mask[cell] == 2 else (cell + 1) % n
        reject(f"shape_at_transition_{cell}",
               lambda _, copied: _change(copied / "psi.bin", psi_shape, (1, face, 1), DELTA),
               "physics", metric="horizontal_force", cell=cell, face=face)
        reject(f"pressure_at_transition_{cell}",
               lambda _, copied: _change(copied / "pressure.bin", pressure_shape,
                                         (0, cell, slice(1, None)), [DELTA, -DELTA]),
               "physics", metric="pressure_gradient", cell=cell, stages=(0,))

    reject("seam", lambda _, copied: _change(copied / "psi.bin", psi_shape, (1, n, 0), DELTA), "seam")
    absent = np.flatnonzero(mask[1:] == 1) + 1
    if absent.size:
        reject("padding", lambda _, copied: _change(copied / "psi.bin", psi_shape,
                                                     (1, absent[0], 1), DELTA), "padding")

    reject("endpoint_elevation", lambda _, copied: _change(copied / "eta.bin", eta_shape, (1, 2), DELTA),
           "physics", metric="continuity", stages=(0, 1))
    # Pick a late unsaved endpoint at an interior cell away from the seam.
    reject("late_off_probe", lambda _, copied: _change(copied / "eta.bin", eta_shape, (steps - 1, 6), DELTA),
           "physics", metric="continuity", stages=(steps - 2, steps - 1))
    reject("saved_eta", lambda trial, _: _change(trial, native_shape, (1, 3), DELTA), "saved_eta")
    reject("saved_q", lambda trial, _: _change(trial, native_shape, (1, n + 3), DELTA), "saved_q")
    reject("native_timestamp", lambda trial, _: _change(trial, native_shape, (-1, 0), DELTA), "native_time")
    reject("audit_timestamp", lambda _, copied: _change(copied / "time.bin", (steps + 1,), 1, DELTA),
           "audit_time")

    def truncate(path):
        size = path.stat().st_size
        with path.open("r+b") as stream:
            stream.truncate(size - 1)

    reject("audit_truncation", lambda _, copied: truncate(copied / "pressure.bin"), "pressure.bin_length")
    reject("native_truncation", lambda trial, _: truncate(trial), "native.bin_length")
    reject("nonfinite_trace", lambda _, copied: _change(copied / "pressure.bin", pressure_shape,
                                                        (steps - 1, 4, 2), np.nan, replace=True),
           "pressure_finite")
    reject("nonfinite_native", lambda trial, _: _change(trial, native_shape, (-1, -1), np.inf, replace=True),
           "native_finite")

    return {"passed": True, "case": case, "rejections": outcomes}
