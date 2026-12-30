"""Sharp, stationary junction in still water. Half-line impedances on a shared face."""

import json
from math import asin, atan, pi, sin, sqrt

import numpy as np

DX, DT = 1 / 16, 1 / 32
TOL = 1e-10
K = np.diag([1.0, 1 / 5, 1 / 9])
G = np.array([[1 / 3, -1 / 15, 0], [-1 / 15, 2 / 105, -1 / 315], [0, -1 / 315, 2 / 693]])


def require(condition, reason):
    if not condition:
        raise ArithmeticError(reason)


def cubic_frequency(j):
    k = 2 * pi * j / 128
    require(0 < k * DX < pi, "outside positive cubic wavenumbers below Nyquist")
    kappa = 2 * sin(k * DX / 2) / DX
    x = kappa**2
    r = (1 + 3 * x / 7 + x**2 / 105) / (1 + 2 * x / 21)
    return kappa / sqrt(r)


class HalfLine:
    """Use outward lattice distance on either side. The last eigenmode propagates."""

    def __init__(self, degree, shared_size, sigma):
        n = (degree + 1) // 2
        self.inject = np.eye(n, shared_size)
        self.k = K[:n, :n]
        self.a = -sigma**2 * G[:n, :n]
        self.a[0, 0] += 1
        self.mass = (DX * sigma)**2
        scale = np.diag(1 / np.sqrt(self.k.diagonal()))
        lam, basis = np.linalg.eigh(scale @ self.a @ scale)
        require(np.all(lam[:-1] < 0) and 4 * lam[-1] > self.mass, "outside common passband")
        self.v = scale @ basis
        if self.v[0, -1] < 0:
            self.v[:, -1] *= -1
        require(self.v[0, -1] > 0, "missing propagating discharge")
        self.theta = 2 * asin(sqrt(self.mass / (4 * lam[-1])))
        self.weight = lam[-1] * sin(self.theta)
        # For lambda < 0 the two roots are exp(+-alpha), alpha > 0.
        decay = 2 * np.arcsinh(np.sqrt(-self.mass / (4 * lam[:-1])))
        self.z = np.r_[np.exp(-decay), np.exp(1j * self.theta)]
        self.b = self.mass / 2 - lam[:-1] * (1 - self.z[:-1].real)
        self.trace = self.v.T @ self.k @ self.inject
        self.port = sqrt(self.weight) * self.trace[-1]
        self.impedance = self.trace.T @ np.diag(np.r_[-self.b, -1j * self.weight]) @ self.trace

    def fields(self, q, side, omit=False):
        """Columns correspond to unit flux amplitude from the left and from the right."""
        x0 = self.inject @ q
        incident = np.zeros_like(x0)
        incident[-1, side] = 1 / sqrt(self.weight)
        outgoing = self.trace @ q - incident
        if omit:
            outgoing[0, 0] = 0  # remove the most negative lambda for left incidence
        z = self.z[:, None]
        x1 = self.v @ (z * outgoing + incident / z)
        x2 = self.v @ (z**2 * outgoing + incident / z**2)
        force = self.inject.T @ self.a @ (x0 - x1)
        flux = np.imag(np.sum(x0.conj() * (self.a @ x1), axis=0))
        reactive = self.b @ abs(outgoing[:-1])**2
        interior = relative(self.a @ (x1 - x0), self.a @ (x1 - x2), -self.mass * self.k @ x1)
        return force, flux, reactive, interior


def relative(*terms):
    """Residual norm divided by summed term norms, independently per incidence."""
    scale = sum(np.linalg.norm(term, axis=0) for term in terms)
    require(np.all(scale > 0), "undefined relative residual")
    return np.linalg.norm(sum(terms), axis=0) / scale


def solve(j, left, right, omit=False):
    require(left in (3, 5) and right in (3, 5), "degree must be 3 or 5")
    size = (min(left, right) + 1) // 2
    sigma = cubic_frequency(j)
    l_side = HalfLine(left, size, sigma)
    r_side = HalfLine(right, size, sigma)
    ports = np.stack((l_side.port, r_side.port))
    q = np.linalg.solve(l_side.impedance + r_side.impedance, -2j * ports.T)
    scattering = ports @ q - np.eye(2)

    # Reconstruct the nearest two faces on each side and use native differences.
    fl, jl, bl, il = l_side.fields(q, 0)
    fr, jr, br, ir = r_side.fields(q, 1, omit)
    inertia = -l_side.mass * K[:size, :size] @ q
    junction = relative(fl, fr, inertia)
    if omit:
        return float(junction[0])

    reflection = np.diag(scattering)
    checks = {
        "junction": np.max(junction),
        "adjacent": np.max([il, ir]),
        "flux_balance": np.max(abs(jl + jr)),
        "flux_normalization": np.max(abs(np.stack((jl, jr)) - (abs(scattering)**2 - np.eye(2)))),
        "unitarity": np.max(abs(scattering.conj().T @ scattering - np.eye(2))),
        "reciprocity": abs(scattering[0, 1] - scattering[1, 0]),
        "reactive_balance": np.max(abs(2 * reflection.imag - bl - br)),
    }
    if left == right:
        checks["identical"] = np.max(abs(scattering - np.array([[0, 1], [1, 0]])))
    else:
        require(np.all(reflection.imag > 0) and np.all(bl + br > 0), f"missing reflection at j={j}")
    for name, value in checks.items():
        require(0 <= value <= TOL, f"{name} failed at j={j}, {left}/{right}: {value}")
    return {
        "R_left": complex(reflection[0]), "T_left": complex(scattering[1, 0]),
        "R_right": complex(reflection[1]), "T_right": complex(scattering[0, 1]),
        "sigma": sigma, "nu": 2 * atan(sigma * DT / 2) / DT,
        "theta_left": l_side.theta, "theta_right": r_side.theta,
        "checks": {key: float(value) for key, value in checks.items()},
    }


def predict(j, left=3, right=5):
    """Flux-normalized amplitudes at face zero. Suffix denotes the incident side."""
    return solve(j, left, right)


def verify():
    bad = solve(28, 3, 5, omit=True)
    require(np.isfinite(bad) and bad > TOL, "missed omitted quintic evanescent mode")
    runs = {}
    for left, right in ((3, 3), (5, 5), (3, 5)):
        results = [predict(j, left, right) for j in range(18, 39)]
        runs[f"{left}/{right}"] = {
            "max_errors": {
                key: max(row["checks"][key] for row in results) for key in results[0]["checks"]
            },
            "min_imaginary_reflection": min(
                row[key].imag for row in results for key in ("R_left", "R_right")
            ),
        }
    return {
        "passed": True, "tolerance": TOL, "indices": list(range(18, 39)),
        "omitted_mode": {"j": 28, "junction": bad, "rejected": True}, "runs": runs,
    }


if __name__ == "__main__":
    print(json.dumps(verify(), indent=2, allow_nan=False))
