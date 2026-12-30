"""Independent native-face matching and pressure power for the Q12-J junction."""

import numpy as np
from numpy.polynomial.legendre import leggauss


DX = 1 / 16
DT = 1 / 32
MATCH_FACE = 4
POWERS = np.arange(1, 6, 2)

_points, _weights = leggauss(8)
Y = (_points[:, None] + 1) / 2
W = _weights / 2
BASIS = Y**POWERS
SLOPE = POWERS * Y ** (POWERS - 1)
PRIMITIVE_TO_SURFACE = (1 - Y ** (POWERS + 1)) / (POWERS + 1)
STIFFNESS = SLOPE.T @ (W[:, None] * SLOPE)
MASS = BASIS.T @ (W[:, None] * BASIS)
TOP = np.ones(len(POWERS))


def _column_frequency(k):
    kappa = 2 * np.sin(k * DX / 2) / DX
    top = TOP[:2]
    matrix = STIFFNESS[:2, :2] + kappa**2 * MASS[:2, :2]
    # Minimize a.T @ matrix @ a at fixed top discharge top.T @ a = 1.
    reaction = 1 / (top @ np.linalg.solve(matrix, top))
    return kappa / np.sqrt(reaction)


def _pressure(faces, sigma):
    difference = np.diff(faces, axis=0) / DX
    elevation = difference.sum(axis=1) / (1j * sigma)
    return elevation[:, None] + 1j * sigma * (difference @ PRIMITIVE_TO_SURFACE.T)


def _power(faces, pressure):
    # Pressure is cell centered, velocity is on a face. Average adjacent cells.
    velocity = faces[1:-1] @ SLOPE.T
    average_pressure = (pressure[:-1] + pressure[1:]) / 2
    return np.real((velocity.conj() * average_pressure) @ W) / 2


def _lead(size, sigma):
    top = TOP[:size]
    stiffness = STIFFNESS[:size, :size]
    inertia = MASS[:size, :size] - np.outer(top, top) / sigma**2
    # A homogeneous face with spatial factor z satisfies (K + X C) a = 0,
    # where X = (2 - z - 1/z) / DX**2. Solve the symmetric problem for -1/X.
    inverse_cholesky = np.linalg.solve(np.linalg.cholesky(stiffness), np.eye(size))
    values, vectors = np.linalg.eigh(inverse_cholesky @ inertia @ inverse_cholesky.T)
    if values[0] >= -DX**2 / 4 or np.any(values[1:] <= 0):
        raise ValueError("Expected one propagating pair and one decaying root per remaining lead mode")
    profiles = inverse_cholesky.T @ vectors
    profiles = np.pad(profiles, ((0, len(POWERS) - size), (0, 0)))
    theta = 2 * np.arcsin(DX / (2 * np.sqrt(-values[0])))
    progressive = profiles[:, 0] / profiles[:, 0].sum()
    unit_discharge_faces = np.exp(1j * theta * np.arange(-1, 2))[:, None] * progressive
    flux = _power(unit_discharge_faces, _pressure(unit_discharge_faces, sigma))[0]
    if flux <= 0:
        raise ValueError("Increasing phase must carry positive pressure power")
    progressive /= np.sqrt(flux)
    b = 2 + DX**2 / values[1:]
    decay = 2 / (b + np.sqrt((b - 2) * (b + 2)))
    evanescent = profiles[:, 1:] / np.linalg.norm(profiles[:, 1:], axis=0)
    return theta, progressive, decay, evanescent


def _trials(face_numbers, sizes, left_lead, right_lead, include_evanescent):
    # The two extra faces let both matching faces keep their full native stencil.
    interior = slice(2, -2)
    total = sum(sizes[interior]) + 2
    if include_evanescent:
        total += len(left_lead[2]) + len(right_lead[2])
    trials = np.zeros((len(face_numbers), len(POWERS), total + 2), dtype=complex)

    column = 2
    for row in range(2, len(face_numbers) - 2):
        size = sizes[row]
        trials[row, :size, column:column + size] = np.eye(size)
        column += size

    for port, (side, lead) in enumerate(((-1, left_lead), (1, right_lead))):
        theta, progressive, decay, evanescent = lead
        for row in np.flatnonzero(side * face_numbers >= MATCH_FACE):
            face = face_numbers[row]
            phase = np.exp(1j * side * theta * face)
            trials[row, :, port] = phase * progressive
            trials[row, :, total + port] = phase.conjugate() * progressive
            if include_evanescent:
                trials[row, :, column:column + len(decay)] = evanescent * decay ** (abs(face) - MATCH_FACE)
        if include_evanescent:
            column += len(decay)
    return trials


def _weak_terms(faces, sigma):
    # Surface continuity and the harmonic midpoint momentum equation give
    # K psi + D.T (M - top top.T / sigma**2) D psi = 0.
    inertia = MASS - np.outer(TOP, TOP) / sigma**2
    horizontal = np.einsum("ab,jbc->jac", STIFFNESS, faces[1:-1])
    vertical_and_surface = np.einsum("ab,jbc->jac", inertia, -np.diff(faces, n=2, axis=0) / DX**2)
    return horizontal, vertical_and_surface


def _relative_balance(first, second, sizes):
    return max(
        float(np.linalg.norm(a[:size] + b[:size]) / (np.linalg.norm(a[:size]) + np.linalg.norm(b[:size])))
        for a, b, size in zip(first, second, sizes, strict=True)
    )


def verify(j, left=3, right=5, *, include_evanescent=True):
    """Return flux-normalized scattering amplitudes and independent balance checks.

    Here j is the incident cubic mode index, used even for the quintic control.
    The modes use exp(-i nu t), increasing-x exp(i theta face), and face 0 as
    their phase origin. Each propagating vector has positive real top discharge
    and unit magnitude of time-averaged midpoint pressure power. All residuals
    maximize the Euclidean norm of the imbalance divided by the sum of the two
    balancing term norms on each native face, over both directions of incidence.
    Flux discrepancies use unit incident pressure power in each direction.

    Suppressing evanescent modes leaves an overdetermined stencil. The returned
    diagnostics then test the best least-squares fit to the native weak rows.
    """
    if (left, right) not in ((3, 3), (3, 5), (5, 5)):
        raise ValueError("Expected a cubic-to-quintic junction or an identical-order control")
    cubic_wavenumber = 2 * np.pi * j / 128
    sigma = _column_frequency(cubic_wavenumber)
    nu = 2 * np.arctan(sigma * DT / 2) / DT
    sigma = 2 * np.tan(nu * DT / 2) / DT
    left_lead = _lead((left + 1) // 2, sigma)
    right_lead = _lead((right + 1) // 2, sigma)
    cubic_angle = cubic_wavenumber * DX
    if left == 3 and not np.isclose(left_lead[0], cubic_angle, atol=0, rtol=1e-10):
        raise ValueError("Cubic lead phase does not match the prescribed physical wavenumber")
    face_numbers = np.arange(-MATCH_FACE - 1, MATCH_FACE + 2)
    sizes = np.where(face_numbers <= 0, (left + 1) // 2, (right + 1) // 2)
    trials = _trials(face_numbers, sizes, left_lead, right_lead, include_evanescent)
    horizontal, vertical_and_surface = _weak_terms(trials, sigma)
    rows = np.concatenate([
        block[:size]
        for block, size in zip(horizontal + vertical_and_surface, sizes[1:-1], strict=True)
    ])
    matrix, incident = rows[:, :-2], rows[:, -2:]
    if include_evanescent:
        solutions = np.linalg.solve(matrix, -incident)
    else:
        solutions = np.linalg.lstsq(matrix, -incident, rcond=None)[0]

    scattering = solutions[:2]
    faces = trials[:, :, :-2] @ solutions + trials[:, :, -2:]
    horizontal, vertical_and_surface = _weak_terms(faces, sigma)
    weak_residual = 0.0
    pressure_residual = 0.0
    powers = []
    for port in range(2):
        weak_residual = max(weak_residual, _relative_balance(
            horizontal[:, :, port], vertical_and_surface[:, :, port], sizes[1:-1],
        ))
        profiles = faces[:, :, port]
        pressure = _pressure(profiles, sigma)
        slope_test = W[:, None] * SLOPE
        acceleration = (-1j * sigma * (profiles[1:-1] @ SLOPE.T)) @ slope_test
        pressure_jump = (np.diff(pressure, axis=0) / DX) @ slope_test
        pressure_residual = max(pressure_residual, _relative_balance(
            acceleration, pressure_jump, sizes[1:-1],
        ))
        powers.append(_power(profiles, pressure))

    reflection_left, transmission_right = scattering[0]
    transmission_left, reflection_right = scattering[1]
    expected_left = np.array([1 - abs(reflection_left)**2, -abs(transmission_right)**2])
    expected_right = np.array([abs(transmission_left)**2, abs(reflection_right)**2 - 1])
    local_power = np.array(powers).T
    flux_error = np.max(np.abs(local_power[:, None, :] - [expected_left, expected_right]))
    return {
        "R_left": complex(reflection_left),
        "T_left": complex(transmission_left),
        "R_right": complex(reflection_right),
        "T_right": complex(transmission_right),
        "sigma": float(sigma),
        "nu": float(nu),
        "theta_left": float(left_lead[0]),
        "theta_right": float(right_lead[0]),
        "residual": max(weak_residual, pressure_residual),
        "weak_residual": weak_residual,
        "pressure_residual": pressure_residual,
        "flux_error": float(flux_error),
        "reciprocity_error": float(abs(transmission_left - transmission_right)),
        "unitarity_error": float(np.max(np.abs(scattering.conj().T @ scattering - np.eye(2)))),
        "local_power": local_power.tolist(),
    }
