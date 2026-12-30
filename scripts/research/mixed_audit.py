"""Audit Q12-N binary evidence using the periodic weak law in monomials."""

from hashlib import sha256
from pathlib import Path

import numpy as np


H = 1 / 16
DT = 1 / 32
A = 1e-3
SAVE = 4
LIMIT = 1e-10
F64 = np.dtype("<f8")
# Rows map the exported y and (y³ − y)/2 coefficients to y and y³.
TO_MONOMIAL = np.array([[1.0, 0.0], [-0.5, 0.5]])
SMALL_INTERVALS = {"small-a": (2, 8), "small-b": (3, 9), "constant": (2, 8)}
CASES = ("mixed", "one", "cubic", "small-a", "small-b", "small-one", "small-cubic", "constant")


class AuditError(ValueError):
    """Report a structural check or retain the numerical report on rejection."""

    def __init__(self, check, detail, report=None):
        super().__init__(f"{check}: {detail}")
        self.check = check
        self.report = report


def _layout(case):
    if case not in CASES:
        raise AuditError("case", f"unknown case {case!r}")
    n, steps = (8192, 7168) if case in ("mixed", "one", "cubic") else (12, 8)
    mask = np.full(n, 1 if case in ("one", "small-one") else 2, dtype=np.uint8)
    if case == "mixed":
        mask[2721:4256] = 1
    elif case in SMALL_INTERVALS:
        left, right = SMALL_INTERVALS[case]
        mask[left + 1:right] = 1
    return n, steps, mask


def _read(path, dtype, shape):
    length = int(np.prod(shape)) * dtype.itemsize
    if path.stat().st_size != length:
        raise AuditError(f"{path.name}_length", f"expected {length} bytes")
    return np.memmap(path, mode="r", dtype=dtype, shape=shape)


def _require(check, valid, offsets):
    if not valid.all():
        bad = np.unravel_index(valid.argmin(), valid.shape)
        indices = [int(i + start) for i, start in zip(bad, offsets, strict=True)]
        raise AuditError(check, f"invalid sample at {indices}")


def _launch(case, n):
    faces = np.arange(n)
    cells = faces + 0.5
    if case == "constant":
        return np.full(n, A), np.full(n, A / 2)
    if n == 12:
        eta = A * (np.cos(2 * np.pi * cells / n) + 0.3 * np.sin(4 * np.pi * cells / n))
        q = A * (0.8 * np.sin(2 * np.pi * faces / n) + 0.2 * np.cos(4 * np.pi * faces / n))
        return eta, q

    eta, q = np.zeros(n), np.zeros(n)
    for first, last, carrier, width in ((72, 152, 2 * np.pi * 28 / 128, 0.22), (6, 35, 0.25, 0.0625)):
        k = 2 * np.pi * np.arange(first, last + 1) / (n * H)
        band = np.exp(-0.5 * ((k - carrier) / width)**2)
        amplitude = (A / band.sum()) * band * np.sinc(k * H / (2 * np.pi))
        speed = np.sqrt(np.tanh(k) / k)
        eta += np.cos(np.outer(cells * H - 10, k)) @ amplitude
        q += np.cos(np.outer(faces * H - 10, k)) @ (amplitude * speed / np.cos(k * H / 2))
    return eta, q


class _Maxima:
    def __init__(self):
        self.maxima = {}
        self.indices = {}

    def add(self, check, errors, first, points=None):
        """Store the maximum and global indices; stage indices refer to the left endpoint."""
        errors = np.abs(errors)
        invalid = ~np.isfinite(errors)
        index = np.unravel_index((invalid if invalid.any() else errors).argmax(), errors.shape)
        value = float(errors[index])
        if check in self.maxima:
            previous = self.maxima[check]
            if previous is None or value <= previous:
                return
        step, *local = map(int, index)
        if points is not None:
            local[0] = int(points[local[0]])
        self.maxima[check] = value if np.isfinite(value) else None
        self.indices[check] = [step + first, *local]

    def report(self):
        return {"maxima": self.maxima, "worst_indices": self.indices}


class _Physics:
    def __init__(self, mask):
        self.n = len(mask)
        self.active_cubic = mask == 2
        self.stats = _Maxima()
        right_mask = np.roll(mask, -1)
        self.transitions = {
            int(i): _Maxima() for i in np.flatnonzero(mask != right_mask)
        }
        self.adjacent_faces = {
            face: _Maxima() for cell in self.transitions for face in (cell, (cell + 1) % self.n)
        }
        self.seam = _Maxima()
        self.seam_cells = np.array([self.n - 1, 0])
        self.mass0 = self.energy0 = None

        nodes, weights = np.polynomial.legendre.leggauss(8)
        y, w = (nodes + 1) / 2, weights / 2
        self.profile = np.stack((y, y**3))
        slope = np.stack((np.ones_like(y), 3 * y**2))
        pressure = np.stack((np.ones_like(y), y**2, y**4))
        self.pressure_slope = np.stack((np.zeros_like(y), 2 * y, 4 * y**3))
        self.profile_gram = (self.profile * w) @ self.profile.T
        self.slope_gram = (slope * w) @ slope.T
        self.pressure_moment = (pressure * w) @ slope.T

    def _cells(self, key, values, first):
        scaled = values / A
        self.stats.add(key, scaled, first)
        for cell, stats in self.transitions.items():
            stats.add(key, scaled[:, cell:cell + 1], first, [cell])
        self.seam.add(key, scaled[:, self.seam_cells], first, self.seam_cells)

    def launch(self, case, eta, psi):
        elevation, discharge = _launch(case, self.n)
        self._cells("launch_eta", eta[None, :] - elevation, 0)
        self.stats.add("launch_q", (psi[None, :-1, 0] - discharge) / A, 0)

    def saved(self, first, eta, psi, native):
        saved_eta = native[:, 1:1 + self.n]
        saved_q = native[:, 1 + self.n:1 + 2 * self.n]
        # Both views describe the very same values written at each save.
        for key, actual, wanted in (("saved_eta", saved_eta, eta),
                                     ("saved_q", saved_q, (psi[:, :-1, 0] + psi[:, 1:, 0]) / 2)):
            bad = actual != wanted
            if bad.any():
                row, cell = np.unravel_index(bad.argmax(), bad.shape)
                raise AuditError(key, f"mismatch at step {first + SAVE * row}, cell {cell}")

    def stages(self, first, eta, psi, pressure):
        eta_mid = (eta[:-1] + eta[1:]) / 2
        q_mid = (psi[:-1, :, 0] + psi[1:, :, 0]) / 2
        self._cells("continuity", np.diff(eta, axis=0) / DT + np.diff(q_mid, axis=1) / H, first)
        self._cells("pressure_surface", pressure.sum(axis=-1) - eta_mid, first)
        # The frozen even powers give P'(0) = 0 identically.
        self._cells("pressure_bed_gradient", pressure @ np.zeros(3), first)

        acceleration = (np.diff(psi, axis=0) / DT) @ TO_MONOMIAL
        da = np.diff(acceleration, axis=1) / H
        self._cells("pressure_gradient", pressure @ self.pressure_slope - da @ self.profile, first)

        pressure_jump = np.roll(pressure, 1, axis=1) - pressure
        force = acceleration[:, :-1] @ self.slope_gram - (pressure_jump / H) @ self.pressure_moment
        force[:, ~self.active_cubic, 1] = 0
        force /= A
        self.stats.add("horizontal_force", force, first)
        for cell, stats in self.transitions.items():
            faces = [cell, (cell + 1) % self.n]
            stats.add("horizontal_force", force[:, faces], first, faces)
        for face, stats in self.adjacent_faces.items():
            stats.add("horizontal_force", force[:, face:face + 1], first, [face])
        self.seam.add("horizontal_force", force[:, :1], first, [0])

    def invariants(self, first, eta, psi):
        # The periodic kinetic sum counts the seam face once and the seam cell once.
        profiles = psi @ TO_MONOMIAL
        divergence = np.diff(profiles, axis=1) / H
        unique = profiles[:, :-1]
        kinetic = ((unique @ self.slope_gram) * unique + (divergence @ self.profile_gram) * divergence)
        energy = H / 2 * (np.sum(eta**2, axis=1) + kinetic.sum(axis=(1, 2)))
        mass = H * eta.sum(axis=1)
        if first == 0:
            self.mass0, self.energy0 = float(mass[0]), float(energy[0])
            if not np.isfinite(self.energy0) or self.energy0 <= 0:
                raise AuditError("energy", "expected positive finite launch energy")
        self.stats.add("mass_drift", (mass - self.mass0) / (A * self.n * H), first)
        self.stats.add("energy_drift", (energy - self.energy0) / self.energy0, first)

    def report(self):
        return {
            **self.stats.report(),
            "transitions": [
                {"mixed_cell": c, **stats.report(), "test_faces": [
                    {"face": f, **self.adjacent_faces[f].report()} for f in (c, (c + 1) % self.n)
                ]}
                for c, stats in self.transitions.items()
            ],
            "seam": {"face": 0, "cells": self.seam_cells.tolist(), **self.seam.report()},
            "initial_mass": self.mass0,
            "initial_energy": self.energy0,
        }


def verify(case: str, output: Path, audit: Path) -> dict:
    """Check all steps and return scaled maxima, global worst indices and canonical digests."""
    n, steps, mask = _layout(case)
    saves = steps // SAVE + 1
    recorded_mask = _read(audit / "mask.bin", mask.dtype, (n,))
    _require("mask", recorded_mask == mask, (0,))
    trace = {
        "time": _read(audit / "time.bin", F64, (steps + 1,)),
        "eta": _read(audit / "eta.bin", F64, (steps + 1, n)),
        "psi": _read(audit / "psi.bin", F64, (steps + 1, n + 1, 2)),
        "pressure": _read(audit / "pressure.bin", F64, (steps, n, 3)),
        "native": _read(output, F64, (saves, 1 + 3 * n)),
    }
    hashes = {key: sha256() for key in (*trace, "bed")}
    physics = _Physics(mask)
    padding = np.flatnonzero(mask == 1)
    for first in range(0, steps, 32):
        stop = min(first + 32, steps)
        saved_first, saved_stop = first // SAVE, stop // SAVE
        endpoints = slice(first, stop + 1)
        time, eta, psi = (trace[key][endpoints] for key in ("time", "eta", "psi"))
        pressure = trace["pressure"][first:stop]
        native = trace["native"][saved_first:saved_stop + 1]
        expected_times = DT * np.arange(first, stop + 1)
        _require("audit_time", time.view("<u8") == expected_times.astype(F64).view("<u8"), (first,))
        _require("native_time", native[:, 0].view("<u8") == time[::SAVE].view("<u8"), (saved_first,))

        for key, values, start in (("eta", eta, first), ("psi", psi, first),
                                   ("pressure", pressure, first), ("native", native, saved_first)):
            _require(f"{key}_finite", np.isfinite(values), (start, *(0,) * (values.ndim - 1)))
        _require("seam", psi[:, 0].view("<u8") == psi[:, -1].view("<u8"), (first, 0))
        bad_padding = psi[:, padding, 1] != 0
        if bad_padding.any():
            row, index = np.unravel_index(bad_padding.argmax(), bad_padding.shape)
            raise AuditError("padding", f"nonzero absent slot at step {first + row}, face {padding[index]}")

        if first == 0:
            physics.launch(case, eta[0], psi[0])
        physics.saved(first, eta[::SAVE], psi[::SAVE], native)
        with np.errstate(over="ignore", invalid="ignore"):
            physics.stages(first, eta, psi, pressure)
            physics.invariants(first, eta, psi)

        # Views share each block endpoint; digest it only the first time.
        start = int(first != 0)
        for key, values in (("time", time[start:]), ("eta", eta[start:]), ("psi", psi[start:]),
                            ("pressure", pressure), ("native", native[start:]),
                            ("bed", native[start:, 1 + 2 * n:])):
            hashes[key].update(values.tobytes(order="C"))

    report = {
        **physics.report(),
        "case": case,
        "steps": steps,
        "saves": saves,
        "blocks": (steps + 31) // 32,
        "native_face_coefficients": int(mask.sum()),
        "limit": LIMIT,
        "trace_sha256": {"mask": sha256(mask.tobytes()).hexdigest(),
                         **{key: digest.hexdigest() for key, digest in hashes.items()}},
    }
    failures = [key for key, value in report["maxima"].items() if value is None or value > LIMIT]
    report["passed"] = not failures
    if failures:
        raise AuditError("physics", f"threshold exceeded for {', '.join(failures)}", report)
    return report
