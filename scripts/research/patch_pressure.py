#!/usr/bin/env python3
"""Verify integer-time bed pressure by independent adjoints in layer velocity coordinates."""

import json

import numpy as np
from scipy import sparse
from scipy.sparse.linalg import splu


DX = 1 / 16
LIMIT = 1e-11
PROBES = np.array([320, 832])
DOMAINS = {"O": (2048, 929), "W": (1024, 1793)}
PLACEMENTS = {"first": (416, 736), "second": (480, 800)}


def orders(geometry, layout):
    n, _ = DOMAINS[geometry]
    count = n if geometry == "O" else n - 1
    levels = np.full(count, 4 if layout == "four" else 2)
    if layout in PLACEMENTS:
        lo, hi = PLACEMENTS[layout]
        faces = np.arange(count) + (geometry == "W")
        levels[(faces > lo) & (faces < hi)] = 4
    elif layout not in ("four", "two"):
        raise ValueError(f"Unknown layout {layout!r}")
    return levels


def divergence(n, periodic):
    """Face-to-cell difference. Eliminate the two wall unknowns or identify the periodic ends."""
    cells = np.arange(n)
    rows = np.repeat(cells, 2)
    signs = np.tile([-1 / DX, 1 / DX], n)
    cols = np.column_stack((cells, cells + 1)).ravel()
    if periodic:
        return sparse.csr_matrix((signs, (rows, cols % n)), shape=(n, n))
    used = (cols > 0) & (cols < n)
    return sparse.csr_matrix((signs[used], (rows[used], cols[used] - 1)), shape=(n, n - 1))


def pressure_rows(n, periodic, levels, probes):
    """Build two observation rows; no temporal data enter either elliptic solve."""
    d = divergence(n, periodic)
    widths = np.repeat(1 / levels, levels)
    offsets = np.cumsum(levels) - levels
    dofs = np.arange(len(widths))
    layer_beds = widths * (dofs - np.repeat(offsets, levels))
    faces = np.repeat(np.arange(len(levels)), levels)

    def form(z):
        # Integral up to z of a unit velocity in each layer. With z=1 this is discharge.
        integrals = np.clip(z - layer_beds, 0, widths)
        basis = sparse.csr_matrix((integrals, (faces, dofs)), shape=(len(levels), len(dofs)))
        return d @ basis

    b = form(1)
    mass = sparse.diags(widths, format="csc")
    bed_term = sparse.csr_matrix((n, len(dofs)))
    # On a quarter layer each basis is linear. Two Gauss points integrate every mass product exactly.
    for quarter in range(4):
        for xi in (-1 / np.sqrt(3), 1 / np.sqrt(3)):
            dz_basis = form((quarter + (1 + xi) / 2) / 4)
            mass = mass + (dz_basis.T @ dz_basis) / 8
            bed_term = bed_term + dz_basis / 8

    observe = np.zeros((n, len(probes)))
    for j, face in enumerate(probes):
        observe[(face - 1) % n, j] += 0.5
        observe[face % n, j] += 0.5
    # p_b = eta - C M^{-1} B^T eta. M is symmetric and C = integral of D applied to the basis.
    rhs = bed_term.T @ observe
    solution = splu(mass.tocsc()).solve(rhs)
    return observe - b @ solution


def score(eta, measured, rows):
    expected = eta @ rows
    difference = np.abs(expected - measured)
    per_probe = difference.max(axis=0)
    return {
        "passed": bool(np.all(per_probe <= LIMIT)),
        "limit": LIMIT, "saved_count": len(eta),
        "max_abs_pressure_mismatch": float(per_probe.max()),
        "max_abs_mismatch_by_probe": per_probe.tolist(),
        "worst_saved_index_by_probe": difference.argmax(axis=0).tolist(),
        "max_abs_reconstructed_by_probe": np.abs(expected).max(axis=0).tolist(),
        "max_abs_measured_by_probe": np.abs(measured).max(axis=0).tolist(),
    }


def verify_pressure(geometry, layout, eta, pressure):
    if geometry not in DOMAINS:
        raise ValueError(f"Unknown geometry {geometry!r}")
    n, r = DOMAINS[geometry]
    for values, shape in ((eta, (r, n)), (pressure, (r, 2))):
        array = np.asarray(values)
        if array.dtype.kind not in "iuf" or array.shape != shape or not np.isfinite(array).all():
            raise ValueError(f"Expected finite real fields with shape {shape}")
    rows = pressure_rows(n, geometry == "O", orders(geometry, layout), PROBES)
    result = score(eta, pressure, rows)
    return {**result, "geometry": geometry, "layout": layout}


def uniform_gain(k, order):
    """Closed-form sine-hyperbolic solution of the uniform vertical nodal recurrence."""
    kappa = 2 * np.sin(k * DX / 2) / DX
    h = 1 / order
    diag = 2 / h + 2 * kappa**2 * h / 3
    off = -1 / h + kappa**2 * h / 6
    theta = np.arccosh(-diag / (2 * off))
    interior = np.sinh(order * theta)
    bed = -off * np.sinh(theta) / interior
    surface = diag / 2 + off * np.sinh((order - 1) * theta) / interior
    return bed / surface


def controls():
    results = {}
    near = np.array([1, 62])
    n = 64
    x = (np.arange(n) + 0.5) * DX
    for periodic in (False, True):
        for order in (2, 4):
            k = (2 if periodic else 1) * np.pi / (n * DX)
            eta = np.cos(k * x - (0.6 if periodic else 0))[None, :] / 1000
            pressure = uniform_gain(k, order) * (eta[:, near - 1] + eta[:, near]) / 2
            levels = np.full(n if periodic else n - 1, order)
            rows = pressure_rows(n, periodic, levels, near)
            results[f"uniform_{'O' if periodic else 'W'}_{order}"] = score(eta, pressure, rows)

    # A reflecting end is the symmetry plane of a doubled even elevation field with mirrored native order.
    # Place probes one cell from the two patch ends to exercise both mixed stencils.
    for name in PLACEMENTS:
        n, _ = DOMAINS["W"]
        x = (np.arange(n) + 0.5) * DX
        levels = orders("W", name)
        near = np.array(PLACEMENTS[name]) + [-1, 1]
        eta = np.array([np.cos(21 * np.pi * x / (n * DX)), np.cos(32 * np.pi * x / (n * DX))]) / 1000
        even_eta = np.concatenate((eta, eta[:, ::-1]), axis=1)
        doubled = np.r_[2, levels, 2, levels[::-1]]
        oracle = even_eta @ pressure_rows(2 * n, True, doubled, near)
        wall_rows = pressure_rows(n, False, levels, near)
        results[f"mirror_{name}"] = score(eta, oracle, wall_rows)
        damaged = oracle.copy()
        damaged[0, 1] += 0.00005
        results[f"damaged_{name}"] = score(eta, damaged, wall_rows)

    return {"passed": all(v["passed"] == (not k.startswith("damaged")) for k, v in results.items()),
            "controls": results}


if __name__ == "__main__":
    report = controls()
    print(json.dumps(report, indent=2, allow_nan=False))
    raise SystemExit(0 if report["passed"] else 1)
