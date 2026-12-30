"""Cross-check a scalar mixed-space certificate against the frozen uniform problem."""

from fractions import Fraction as F

import numpy as np
from flint import arb

import distant_observations as native
import distant_oracle as uniform
import spacing_reference as ref
import spacing_scoring as scorer
import transition_certificate as cert

H = 1 / 16
DT = 1 / 32
TOL = 1e-10


def require(test, message):
    if not test:
        raise ValueError(message)


def inner(a, b):
    return sum(x * y / F(1 + i + j) for i, x in enumerate(a) for j, y in enumerate(b))


def local_row_tests():
    """Assemble row b0 at the interface from local value and gradient terms."""
    basis = ([0, 1], [0, F(-1, 2), 0, F(1, 2)])
    derivatives = [[i*v for i, v in enumerate(p) if i] for p in basis]
    h, dt = F(1, 16), F(1, 32)
    gram = [inner(basis[0], b) for b in basis]
    stiffness = [inner(derivatives[0], d) for d in derivatives]
    diagonal = h * stiffness[0] + 2 * gram[0] / h

    def row(local):
        total = F()
        for k in range(2):
            left, center, right = (pair[k] for pair in local)
            total += h * stiffness[k] * center + gram[k] * (2*center-left-right) / h
        return total

    def residual(lo, hi, truncate):
        # Other changes are intentionally nonzero and identical on both grids.
        full = [[1, -3], [2, 1], [-1, (hi-lo) / dt]]
        trial = [p.copy() for p in full]
        if truncate:
            trial[-1][1] = 0
        return row(trial) - row(full)

    def number(q):
        return arb(q.numerator) / q.denominator

    for start, end in ((1, 3), (4, -1), (2, 2)):
        expected = residual(start, end, True)
        got = cert.residual_component(arb(start), arb(end))
        increment = cert.radius_increment(arb(start), arb(end))
        require(got.overlaps(number(expected)), "local force sign or scale")
        require(increment.overlaps(number(dt * abs(expected)) / number(diagonal).sqrt()),
                "incorrect diagonal weight")
        require(residual(start, end, False) == 0, "identical space residual")
        if start != end:
            require(expected != 0 and not got.contains(0), "omitted neighbour accepted")
        else:
            require(expected == 0 and got == 0, "static residual")
    return dict(gram01=str(gram[1]), diagonal=str(diagonal), opposite_signs=True,
                identical=True, constant=True, omitted_neighbour_rejected=True)


def beta_check():
    """Build the real elevation covector on the native cells by inverse FFT."""
    controls = native.controls()
    require(all(controls.values()), "frozen off-support, mean or endpoint control")
    errors = {}
    for x in (100, 170):
        phase = np.exp(-1j*native.K*(x-native.ORIGIN))
        phase[-1] = phase[-1].real
        weights = np.fft.irfft(phase / native.CELL_AVERAGE, n=native.N) / 2
        value = np.linalg.norm(weights) / np.sqrt(H)
        error = abs(float(cert.beta0(x))-value)
        require(error <= TOL and abs(weights.sum()-0.5) <= TOL, "point functional norm")
        errors[str(x)] = float(error)
    return dict(absolute_error=errors, spectral_controls=controls)


class EndpointAudit:
    """Independent binary64 midpoint recurrence for actual shape increments."""

    def __init__(self):
        shape, impedance, _, _ = uniform._transfers("cubic", 0)
        self.eta = uniform._LAUNCH.astype(complex)
        self.q = self.eta * uniform._SPEED / uniform._C
        self.weight = shape[:, 1] * np.exp(1j*uniform._K*(170 + H - 10))
        self.mass = (impedance * uniform._C)**2
        self.gamma = DT*np.sin(uniform._K*H/2)/H
        self.square = self.gamma**2 / self.mass
        self.last = -1
        self.previous = None
        self.error = 0.0
        self.delta_error = 0.0

    def __call__(self, step, coefficient):
        require(step == self.last + 1 and step <= 7168, "missing or unordered increment")
        value = (self.weight @ self.q).real
        difference = (value-float(coefficient))/ref.A
        require(np.isfinite(difference) and abs(difference) <= TOL, "cubic face coefficient")
        self.error = max(self.error, float(abs(difference)))
        if step:
            jump = abs(difference-self.previous)
            require(jump <= TOL, "midpoint increment")
            self.delta_error = max(self.delta_error, float(jump))
        self.previous = difference
        self.last = step
        # Apply the two-by-two Cayley transform, independent of phase rotation.
        a, b = 1-self.square, -2j*self.gamma
        self.eta, self.q = ((a*self.eta+b*self.q)/(1+self.square),
                            (a*self.q+b*self.eta/self.mass)/(1+self.square))


class HistoryAudit:
    """Regenerate the two Airy and two cubic reference histories in band units."""

    def __init__(self):
        self.target = scorer.reference_histories()
        mode = uniform._endpoints(*uniform._transfers("cubic", 0)[1:])
        self.cubic = scorer.observations(*uniform.point_modes(mode), times=ref.TIMES,
                                         modes=scorer.MODES, shear=0)
        self.errors = {}

    def __call__(self, x, airy, cubic):
        probe = {100: "near", 170: "far"}[x]
        require(probe not in self.errors, "duplicate probe")
        self.errors[probe] = {}
        for label, series, source in (("airy", airy, self.target), ("cubic", cubic, self.cubic)):
            require(len(series) == 833, "wrong window")
            error = np.max(abs(np.asarray(list(map(float, series)))/ref.A - source[probe]["right"]))
            require(error <= TOL, "probe replay error")
            self.errors[probe][label] = float(error)

