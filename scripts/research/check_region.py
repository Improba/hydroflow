"""Independently verify finite-region traces in monomial coordinates."""

import numpy as np
from scipy import sparse
from scipy.sparse.linalg import splu


DX = 1 / 16
DT = 1 / 32
STRIDE = 4
LIMIT = 1e-10
AMPLITUDE = 1e-3
# With unit depth, gravity and density, the pressure, discharge and time
# scales are rho*g*A = A, A*sqrt(g*H) = A and sqrt(H/g) = 1.
POWERS = np.arange(1, 6, 2)
PRESSURE_POWERS = np.arange(0, 7, 2)
NATIVE_TO_MONOMIAL = np.array([
    [1, 0, 0],
    [-1 / 2, 1 / 2, 0],
    [3 / 8, -10 / 8, 7 / 8],
])
STAGE_CHECKS = ("continuity", "pressure_surface", "pressure_bed_gradient", "pressure_gradient",
                "horizontal_force")
CHECKS = (*STAGE_CHECKS, "launch_stationarity", "saved_stationarity", "saved_bed_pressure")


def _difference(n, periodic):
    """One seam face in O and no rigid-wall unknowns in W."""
    cells = np.repeat(np.arange(n), 2)
    faces = cells + np.tile([0, 1], n)
    slopes = np.tile([-1 / DX, 1 / DX], n)
    if periodic:
        return sparse.csr_matrix((slopes, (cells, faces % n)), shape=(n, n))
    internal = (faces > 0) & (faces < n)
    return sparse.csr_matrix((slopes[internal], (cells[internal], faces[internal] - 1)), shape=(n, n - 1))


def _update(maxima, locations, key, values, steps, points, tests=None):
    """Track an absolute maximum and the global coordinates of its sample."""
    if maxima[key] is None or values.size == 0:
        return
    error = np.abs(values) / AMPLITUDE
    invalid = ~np.isfinite(error)
    sample = np.unravel_index((invalid if invalid.any() else error).argmax(), error.shape)
    value = float(error[sample])
    if not np.isfinite(value) or value > maxima[key] or locations[key] is None:
        maxima[key] = value if np.isfinite(value) else None
        locations[key] = [int(steps[sample[0]]), int(points[sample[1]]), *map(int, sample[2:])]
        if tests is not None:
            locations[key].append(int(tests[sample[1]]))


class Checker:
    """Verify native stages and the saved pressure without using solver operators."""

    def __init__(self, n, periodic, degrees):
        degrees = np.asarray(degrees)
        if n < 2 or degrees.shape != (n + 1,) or degrees.dtype.kind not in "iu":
            raise ValueError("Expected the integer degree of every face")
        if not np.isin(degrees, (3, 5)).all() or (periodic and degrees[0] != degrees[-1]):
            raise ValueError("Expected cubic or quintic faces and equal periodic seam degrees")
        self.n = n
        self.cells = np.arange(n)
        self.faces = np.arange(n) if periodic else np.arange(1, n)
        self.mode_counts = (degrees[self.faces] + 1) // 2
        self.modes = np.arange(3) < self.mode_counts[:, None]
        self.left_cells = (self.faces - 1) % n
        self.right_cells = self.faces
        self.mixed_cells = np.flatnonzero(degrees[:-1] != degrees[1:])
        self.blocks = self.steps = self.saves = 0
        self.maxima = dict.fromkeys(CHECKS, 0.0)
        self.worst_indices = dict.fromkeys(CHECKS)
        self.edge_maxima = {int(cell): dict.fromkeys((*STAGE_CHECKS, "saved_bed_pressure"), 0.0)
                            for cell in self.mixed_cells}
        self.edge_indices = {cell: dict.fromkeys(values) for cell, values in self.edge_maxima.items()}

        self.adjacent = {
            cell: np.flatnonzero((self.left_cells == cell) | (self.right_cells == cell))
            for cell in self.edge_maxima
        }
        self.face_maxima = {int(i): {"horizontal_force": 0.0}
                            for indices in self.adjacent.values() for i in indices}
        self.face_indices = {i: {"horizontal_force": None} for i in self.face_maxima}

        nodes, weights = np.polynomial.legendre.leggauss(8)
        y, self.weights = (nodes + 1) / 2, weights / 2
        self.monomial = y[None, :] ** POWERS[:, None]
        self.test_slope = POWERS[:, None] * y[None, :] ** (POWERS[:, None] - 1)
        pressure_shape = y[None, :] ** PRESSURE_POWERS[:, None]
        self.pressure_slope = np.vstack((np.zeros_like(y), PRESSURE_POWERS[1:, None] *
                                        y[None, :] ** (PRESSURE_POWERS[1:, None] - 1)))
        self.slope_moment = (self.test_slope * self.weights) @ self.test_slope.T
        self.pressure_moment = (pressure_shape * self.weights) @ self.test_slope.T
        self.mass, self.surface_divergence, self.bed_integral = self._assemble(periodic)
        self.factor = splu(self.mass.tocsc())
        packed_modes = np.flatnonzero(self.modes.ravel()) % 3
        self.higher_dofs = np.flatnonzero(packed_modes)
        self.test_indices = packed_modes[self.higher_dofs]
        offsets = np.r_[0, np.cumsum(self.mode_counts)[:-1]]
        self.base_dofs = np.repeat(offsets, self.mode_counts)[self.higher_dofs]
        self.higher_faces = np.repeat(self.faces, self.mode_counts)[self.higher_dofs]

    def _assemble(self, periodic):
        """Build M from values and slopes at Gauss nodes in the independent basis."""
        divergence = _difference(self.n, periodic)
        faces = np.repeat(np.arange(self.faces.size), self.mode_counts)
        modes = np.nonzero(self.modes)[1]
        columns = np.arange(modes.size)
        shape = (self.faces.size, modes.size)

        def evaluate(values):
            return sparse.csr_matrix((values[modes], (faces, columns)), shape=shape)

        surface = divergence @ evaluate(np.ones(3))
        mass = sparse.csr_matrix((modes.size, modes.size))
        bed_integral = sparse.csr_matrix((self.n, modes.size))
        for sample, weight in enumerate(self.weights):
            rate = evaluate(self.test_slope[:, sample])
            gradient = divergence @ evaluate(self.monomial[:, sample])
            mass += weight * (rate.T @ rate + gradient.T @ gradient)
            bed_integral += weight * gradient
        return mass, surface, bed_integral

    def _on_cells(self, key, values, steps):
        _update(self.maxima, self.worst_indices, key, values, steps, self.cells)
        for cell, maxima in self.edge_maxima.items():
            _update(maxima, self.edge_indices[cell], key, values[:, cell:cell + 1], steps, [cell])

    def _verify_saved(self, first_step, eta, psi, bed):
        steps = first_step + STRIDE * np.arange(len(bed))
        saved = eta[::STRIDE]
        acceleration = self.factor.solve(self.surface_divergence.T @ saved.T)
        pressure = saved - (self.bed_integral @ acceleration).T
        self._on_cells("saved_bed_pressure", bed - pressure, steps)

        values = (psi[::STRIDE, self.faces, :] @ NATIVE_TO_MONOMIAL)[:, self.modes]
        derivative = (self.mass @ values.T).T
        stationarity = derivative[:, self.higher_dofs] - derivative[:, self.base_dofs]
        if first_step == 0:
            _update(self.maxima, self.worst_indices, "launch_stationarity", stationarity[:1],
                    steps[:1], self.higher_faces, self.test_indices)
        _update(self.maxima, self.worst_indices, "saved_stationarity", stationarity,
                steps, self.higher_faces, self.test_indices)

    def check(self, block):
        """Consume a structurally validated block, accumulating numerical failures."""
        first_step = block["first_step"]
        eta, psi, pressure, bed = (block[key] for key in ("eta", "psi", "pressure", "bed"))
        steps = first_step + np.arange(len(pressure))
        self.blocks += 1
        self.steps += len(pressure)
        self.saves += len(bed) - (first_step != 0)

        eta_rate = np.diff(eta, axis=0) / DT
        eta_midpoint = (eta[:-1] + eta[1:]) / 2
        q_midpoint = (psi[:-1, :, 0] + psi[1:, :, 0]) / 2
        self._on_cells("continuity", eta_rate + np.diff(q_midpoint, axis=1) / DX, steps)

        acceleration = (np.diff(psi, axis=0) / DT) @ NATIVE_TO_MONOMIAL
        divergence = np.diff(acceleration, axis=1) / DX
        self._on_cells("pressure_surface", pressure.sum(axis=-1) - eta_midpoint, steps)
        # All supported even pressure powers have zero derivative at the bed.
        self._on_cells("pressure_bed_gradient", pressure @ np.zeros(4), steps)
        vertical_defect = pressure @ self.pressure_slope - divergence @ self.monomial
        self._on_cells("pressure_gradient", vertical_defect, steps)

        horizontal = acceleration[:, self.faces, :] @ self.slope_moment
        pressure_jump = pressure[:, self.left_cells, :] - pressure[:, self.right_cells, :]
        horizontal -= (pressure_jump / DX) @ self.pressure_moment
        horizontal[:, ~self.modes] = 0.0
        _update(self.maxima, self.worst_indices, "horizontal_force", horizontal, steps, self.faces)
        for cell, maxima in self.edge_maxima.items():
            faces = self.adjacent[cell]
            _update(maxima, self.edge_indices[cell], "horizontal_force", horizontal[:, faces, :],
                    steps, self.faces[faces])

        for i, maxima in self.face_maxima.items():
            _update(maxima, self.face_indices[i], "horizontal_force", horizontal[:, i:i + 1, :],
                    steps, self.faces[i:i + 1])
        self._verify_saved(first_step, eta, psi, bed)

    def report(self):
        """Return the checked maxima in wave scales and the transition-specific records."""
        passed = self.blocks > 0 and all(
            value is not None and value <= LIMIT for value in self.maxima.values()
        )
        return {
            "passed": passed, "limit": LIMIT, "blocks": self.blocks, "steps": self.steps, "saves": self.saves,
            "maxima": self.maxima.copy(), "worst_indices": self.worst_indices.copy(),
            "transitions": [{"mixed_cell": cell, "maxima": self.edge_maxima[cell].copy(),
                             "worst_indices": self.edge_indices[cell].copy(),
                             "test_faces": [
                                 {"face": int(self.faces[i]), "maxima": self.face_maxima[i].copy(),
                                  "worst_indices": self.face_indices[i].copy()}
                                 for i in self.adjacent[cell]
                             ]} for cell in self.edge_maxima],
        }
