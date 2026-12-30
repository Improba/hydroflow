"""Independent polynomial-moment and midpoint check for the packet challenge."""

import numpy as np


def independent(geometry, degree):
    """Return saved probe histories for the specified geometry and odd degree."""
    if geometry not in ("O", "W") or degree not in (3, 5):
        raise ValueError("Expected geometry O or W and degree 3 or 5")

    dx, dt = 1.0 / 16.0, 1.0 / 32.0
    indices = np.arange(18, 39)
    k = 2.0 * np.pi * indices / 128.0
    theta = k * dx / 2.0
    kappa = 2.0 * np.sin(theta) / dx
    h = np.cos(theta)
    c = np.sqrt(np.tanh(k) / k)
    weights = np.exp(-0.5 * ((k - 2.0 * np.pi * 28 / 128.0) / 0.22) ** 2)
    weights *= 0.001 / weights.sum()

    # Integrate the energy of y plus endpoint-zero odd polynomial corrections.
    # Gauss quadrature exactly integrates all polynomial products here.
    nodes, quadrature = np.polynomial.legendre.leggauss(8)
    y, quadrature = (nodes + 1.0) / 2.0, quadrature / 2.0
    powers = np.arange(3, degree + 1, 2)
    basis = y[:, None] ** powers - y[:, None]
    deriv = powers * y[:, None] ** (powers - 1) - 1.0
    mass = basis.T @ (quadrature[:, None] * basis)
    stiffness = deriv.T @ (quadrature[:, None] * deriv)
    base_mass = basis.T @ (quadrature * y)
    base_stiffness = deriv.T @ quadrature
    resistance = np.empty(k.size)
    gain = np.empty(k.size)
    for i, wave in enumerate(kappa):
        coefficients = np.linalg.solve(stiffness + wave**2 * mass,
                                       -base_stiffness - wave**2 * base_mass)
        shape = y + basis @ coefficients
        slope = 1.0 + deriv @ coefficients
        resistance[i] = np.dot(quadrature, slope**2 + wave**2 * shape**2)
        gain[i] = 1.0 - wave**2 * np.dot(quadrature, shape) / resistance[i]

    # State variables are cell elevation and cell-averaged discharge.
    eta = np.ones(k.size, dtype=complex)
    q = c.astype(complex)
    a = -1j * kappa / h
    b = -1j * kappa * h / resistance
    determinant = 1.0 - (dt / 2.0) ** 2 * a * b
    positions = np.array([20.0, 48.0])
    scale = weights * np.sinc(theta / np.pi) * h
    forward = scale[:, None] * np.exp(1j * k[:, None] * (positions - 10.0))
    image = scale[:, None] * np.exp(1j * k[:, None] * (-positions - 10.0))
    nsave = 1025 if geometry == "O" else 1921
    output = {name: np.empty((nsave, 2)) for name in ("eta", "q", "p", "right", "left")}

    for save in range(nsave):
        ep = eta[:, None] * forward
        qp = q[:, None] * forward
        if geometry == "W":
            ei = eta[:, None] * image
            qi = -q[:, None] * image
        else:
            ei = qi = 0.0
        output["eta"][save] = np.real(np.sum(ep + ei, axis=0))
        output["q"][save] = np.real(np.sum(qp + qi, axis=0))
        output["p"][save] = np.real(np.sum(gain[:, None] * (ep + ei), axis=0))
        output["right"][save] = np.real(np.sum((ep + ei + (qp + qi) / c[:, None]) / 2, axis=0))
        output["left"][save] = np.real(np.sum((ep + ei - (qp + qi) / c[:, None]) / 2, axis=0))
        if save + 1 < nsave:
            for _ in range(4):
                rhs_eta = eta + dt / 2.0 * a * q
                rhs_q = q + dt / 2.0 * b * eta
                eta = (rhs_eta + dt / 2.0 * a * rhs_q) / determinant
                q = (rhs_q + dt / 2.0 * b * rhs_eta) / determinant
    return output


if __name__ == "__main__":
    for geometry in ("O", "W"):
        for degree in (3, 5):
            result = independent(geometry, degree)
            assert all(np.isfinite(value).all() for value in result.values())
            assert np.max(np.abs(result["eta"] - result["right"] - result["left"])) < 1e-17
            assert np.max(np.abs(result["eta"])) < 0.002
            print(geometry, degree, result["eta"].shape, "invariants passed")
