"""Independent quadrature assembly and coupled sparse midpoint reference for Q12-N."""

from math import prod
from pathlib import Path

import numpy as np
from scipy import sparse
from scipy.sparse.linalg import splu


H = 1.0 / 16
DT = 1.0 / 32
A = 0.001
TOL = 1e-10
SMALL = {"small-a", "small-b", "small-one", "small-cubic", "constant"}


def layout(case):
    if case not in SMALL | {"mixed", "cubic", "one"}:
        raise ValueError(f"unknown case {case!r}")
    n = 12 if case in SMALL else 8192
    mask = np.full(n, 2, dtype=np.uint8)
    if case in {"small-a", "constant"}:
        mask[3:8] = 1
    elif case == "small-b":
        mask[4:9] = 1
    elif case == "mixed":
        mask[2721:4256] = 1
    elif case in {"one", "small-one"}:
        mask[:] = 1
    return mask, 8 if case in SMALL else 7168


def launch(case, n):
    face = np.arange(n)
    if case == "constant":
        return np.full(n, A), np.full(n, A / 2)
    if case in SMALL:
        f = 2 * np.pi * face / n
        c = 2 * np.pi * (face + 0.5) / n
        return A * (np.cos(c) + 0.3 * np.sin(2 * c)), A * (0.8 * np.sin(f) + 0.2 * np.cos(2 * f))
    eta, discharge = np.zeros(n), np.zeros(n)
    for lo, hi, centre, sigma in [(72, 152, 2 * np.pi * 28 / 128, 0.22), (6, 35, 0.25, 0.0625)]:
        k = 2 * np.pi * np.arange(lo, hi + 1) / 512
        weight = np.exp(-0.5 * ((k - centre) / sigma) ** 2)
        for wave, amp in zip(k, A * weight / weight.sum(), strict=True):
            cell_amp = amp * np.sinc(wave * H / (2 * np.pi))
            speed = np.sqrt(np.tanh(wave) / wave)
            eta += cell_amp * np.cos(wave * ((face + 0.5) * H - 10))
            discharge += cell_amp * speed / np.cos(wave * H / 2) * np.cos(wave * (face * H - 10))
    return eta, discharge


class WeakSystem:
    """Store all top coordinates first, then shape coordinates in face order."""

    def __init__(self, mask):
        n = len(mask)
        self.n = n
        self.faces = np.flatnonzero(mask == 2)
        ns = len(self.faces)
        one = sparse.eye(n, format="csc")
        shape = sparse.csc_matrix((np.ones(ns), (self.faces, np.arange(ns))), shape=(n, ns))
        self.top = sparse.hstack([one, sparse.csc_matrix((n, ns))], format="csc")
        self.shape = sparse.hstack([sparse.csc_matrix((n, n)), shape], format="csc")
        right = sparse.csc_matrix((np.ones(n), (np.arange(n), (np.arange(n) + 1) % n)), shape=(n, n))
        diff = (right - one) / H
        self.b = (diff @ self.top).tocsc()
        self.mean = (one + right) * 0.5
        nodes, weights = np.polynomial.legendre.leggauss(8)
        m = n + ns
        mass = sparse.csc_matrix((m, m))
        self.bed_integral = sparse.csc_matrix((n, m))
        for y, w in zip((nodes + 1) / 2, weights / 2, strict=True):
            profile = y * self.top + ((y**3 - y) / 2) * self.shape
            derivative = self.top + ((3 * y**2 - 1) / 2) * self.shape
            horizontal = diff @ profile
            mass += w * (derivative.T @ derivative + horizontal.T @ horizontal)
            self.bed_integral += w * horizontal
        self.mass = mass.tocsc()
        self.acceleration = splu(self.mass)
        self.kinetic = sparse.block_diag([one, self.mass], format="csc")
        self.skew = sparse.bmat([[None, -self.b], [self.b.T, None]], format="csc")
        self.midpoint = splu(self.kinetic - (DT / 2) * self.skew)

    def minimize(self, top):
        n = self.n
        if not len(self.faces):
            return top.copy()
        shapes = splu(self.mass[n:, n:]).solve(-(self.mass[n:, :n] @ top))
        return np.concatenate([top, shapes])

    def step(self, state):
        rate = self.midpoint.solve(self.skew @ state)
        return state + DT * rate

    def bed(self, eta):
        rate = self.acceleration.solve(self.b.T @ eta)
        return eta - self.bed_integral @ rate

    def stationarity(self, psi):
        # The physical test y^3-y equals twice the exported shape function.
        return 2 * (self.mass @ psi)[self.n:]


def array_file(path, shape, dtype="<f8"):
    if path.stat().st_size != prod(shape) * np.dtype(dtype).itemsize:
        raise ValueError(f"incorrect file length for {path.name}")
    return np.memmap(path, dtype=dtype, mode="r", shape=shape)


def worst(residual, step, faces=None):
    vals = np.abs(np.asarray(residual)) / A
    if not np.all(np.isfinite(vals)):
        raise ValueError(f"nonfinite residual at step {step}")
    i = int(vals.argmax())
    index = int(faces[i]) if faces is not None else i
    return {"scaled_max": float(vals.flat[i]), "step": int(step), "index": index}


class Mismatch(ValueError):
    def __init__(self, report):
        self.report = report
        failures = [k for k, v in report.items() if v["scaled_max"] > TOL]
        super().__init__(f"failed {', '.join(failures)}: {report}")


def enforce(report):
    if any(v["scaled_max"] > TOL for v in report.values()):
        raise Mismatch(report)


def structure(system, mass=None):
    """Check symmetry before using a Hermitian eigensolver on small cases."""
    mass = system.mass if mass is None else mass
    if (mass - mass.T).nnz:
        raise ValueError("kinetic matrix is asymmetric")
    if (system.skew + system.skew.T).nnz:
        raise ValueError("work operator is not skew")
    smallest = float(np.linalg.eigvalsh(mass.toarray())[0])
    if not smallest > 0:
        raise ValueError("kinetic matrix is not positive definite")
    return {"minimum_mass_eigenvalue": smallest, "max_skew_defect": 0.0, "max_symmetry_defect": 0.0}


def verify(case, output: Path, audit: Path):
    mask, steps = layout(case)
    n = len(mask)
    if not np.array_equal(array_file(audit / "mask.bin", (n,), "u1"), mask):
        raise ValueError("incorrect degree mask")
    time = array_file(audit / "time.bin", (steps + 1,))
    native = array_file(output, (steps // 4 + 1, 1 + 3 * n))
    if not np.array_equal(time, DT * np.arange(steps + 1)) or not np.array_equal(time[::4], native[:, 0]):
        raise ValueError("incorrect endpoint or save time")
    eta = array_file(audit / "eta.bin", (steps + 1, n))
    face = array_file(audit / "psi.bin", (steps + 1, n + 1, 2))
    system = WeakSystem(mask)
    details = structure(system) if case in SMALL else {}
    first, top = launch(case, n)
    state = np.concatenate([first, system.minimize(top)])
    faces = system.faces
    absent = np.flatnonzero(mask == 1)
    report = {}

    def record(name, residual, step, indices=None):
        value = worst(residual, step, indices)
        if name not in report or value["scaled_max"] > report[name]["scaled_max"]:
            report[name] = value

    block = min(32, steps)
    for start in range(0, steps, block):
        end = start + block
        etas = eta[start:end + 1]
        traces = face[start:end + 1]
        for local in range(block + 1):
            if local == 0 and start:
                continue
            step = start + local
            if step:
                state = system.step(state)
            if step % 4:
                continue
            trace = traces[local]
            cell_eta = etas[local]
            payload = native[step // 4, 1:].reshape(3, n)
            saved = np.concatenate([trace[:n, 0], trace[faces, 1]])
            record("eta", cell_eta - state[:n], step)
            record("output_eta", payload[0] - state[:n], step)
            record("psi_top", state[n:2 * n] - saved[:n], step)
            if len(faces):
                record("psi_shape", state[2 * n:] - saved[n:], step, faces)
                record("fixed_Q_stationarity", system.stationarity(saved), step, faces)
            if len(absent):
                record("absent_shape", trace[absent, 1], step, absent)
                if np.any(trace[absent, 1] != 0):
                    raise ValueError(f"nonzero absent coordinate at save step {step}")
            if not np.array_equal(trace[0].view("<u8"), trace[-1].view("<u8")):
                raise ValueError(f"unequal seam copies at save step {step}")
            record("cell_q", system.mean @ state[n:2 * n] - payload[1], step)
            record("bed_from_evolution", system.bed(state[:n]) - payload[2], step)
            record("bed_from_saved_eta", system.bed(cell_eta) - payload[2], step)
            if step == 0:
                record("initial_eta", first - cell_eta, step)
                record("initial_Q", top - saved[:n], step)
                if len(faces):
                    record("initial_minimizer", state[2 * n:] - saved[n:], step, faces)
    enforce(report)
    return {"checks": report, "structure": details, "saves": steps // 4 + 1, "steps": steps}


def controls(case, output: Path, audit: Path):
    """Exercise the actual stationarity, symmetry and endpoint pressure checks."""
    if case not in {"small-a", "small-b"}:
        raise ValueError("mixed manufactured layout required")
    mask, steps = layout(case)
    system = WeakSystem(mask)
    n = len(mask)
    top = launch(case, n)[1]
    uniform = WeakSystem(np.full(n, 2))
    truncated = np.concatenate([top, uniform.minimize(top)[n:][system.faces]])
    results = {}

    def reject(name, residual, step, faces=None):
        check = worst(residual, step, faces)
        try:
            enforce({name: check})
        except Mismatch:
            results[name] = check
            return
        raise ValueError(f"sentinel did not reject {name}")

    reject("truncated_initial_shape", system.stationarity(truncated), 0, system.faces)
    # Remove one direction of the cross-interface coupling of a retained shape
    # to its one-coordinate neighbour. Exercise both orientations separately.
    for j in np.flatnonzero(mask != np.roll(mask, -1)):
        k = (j + 1) % n
        cubic, one = (j, k) if mask[j] == 2 else (k, j)
        s = n + np.searchsorted(system.faces, cubic)
        damaged = system.mass.copy()
        damaged[one, s] = 0
        try:
            structure(system, damaged)
        except ValueError as exc:
            if str(exc) != "kinetic matrix is asymmetric":
                raise
            results[f"missing_transpose_cell_{j}"] = {"face": int(cubic), "defect": float(damaged[s, one])}
        else:
            raise ValueError("missing transpose went undetected")

    eta = array_file(audit / "eta.bin", (steps + 1, n))
    pressure = array_file(audit / "pressure.bin", (steps, n, 3))
    native = array_file(output, (steps // 4 + 1, 1 + 3 * n))
    good = native[-1, 1 + 2 * n:]
    endpoint = system.bed(eta[-1])
    enforce({"baseline": worst(endpoint - good, steps)})
    bad = good.copy()
    bad[7] += 1e-6
    reject("perturbed_bed", endpoint - bad, steps)
    reject("midpoint_as_endpoint", endpoint - pressure[-1, :, 0], steps)
    return results
