"""Independent small-grid midpoint controls in odd monomial coordinates."""
import copy
import json
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_region

N = 12
H = 1.0 / 16
DT = 1.0 / 32
STEPS = 8
SCALE = 0.001
POWERS = np.array([1, 3, 5])
K = np.array([[i * j / (i + j - 1) for j in POWERS] for i in POWERS])
G = np.array([[1 / (i + j + 1) for j in POWERS] for i in POWERS])
# Columns contain the native basis in the monomial basis.
BASIS = np.array([[1, -0.5, 3 / 8], [0, 0.5, -10 / 8], [0, 0, 7 / 8]])


def fixture(periodic, degree):
    degrees = np.full(N + 1, degree if isinstance(degree, int) else 3, dtype=int)
    if isinstance(degree, tuple):
        degrees[degree[0] + 1:degree[1]] = 5
    faces = range(N) if periodic else range(1, N)
    entries = [(f, j) for f in faces for j in range((degrees[f] + 1) // 2)]
    size = len(entries)
    inject = np.zeros((N, 3, size))
    flux = np.zeros((N, size))
    for k, (f, j) in enumerate(entries):
        inject[f, j, k] = 1
    diff = np.empty((N, 3, size))
    for c in range(N):
        right = (c + 1) % N if periodic else c + 1
        left_matrix = inject[c] if c < N else np.zeros((3, size))
        right_matrix = inject[right] if right < N else np.zeros((3, size))
        diff[c] = (right_matrix - left_matrix) / H
        flux[c] = diff[c].sum(axis=0)
    mass = np.zeros((size, size))
    for f in faces:
        mass += inject[f].T @ K @ inject[f]
    for d in diff:
        mass += d.T @ G @ d
    # Prescribe a nonzero discharge and minimise kinetic energy subject to it.
    constraint = np.array([inject[f].sum(axis=0) for f in faces])
    xface = np.array(list(faces), dtype=float)
    q = SCALE * (np.sin(2 * np.pi * xface / N) + 0.25 * np.sin(4 * np.pi * xface / N))
    minv_ct = np.linalg.solve(mass, constraint.T)
    x = minv_ct @ np.linalg.solve(constraint @ minv_ct, q)
    cells = np.arange(N) + 0.5
    eta = SCALE * (np.cos(2 * np.pi * cells / N) + 0.2 * np.sin(4 * np.pi * cells / N))
    lhs = mass + DT**2 / 4 * (flux.T @ flux)
    etas, profiles, pressures, beds = [], [], [], []

    def native(state):
        out = np.zeros((N + 1, 3))
        for f in faces:
            out[f] = np.linalg.solve(BASIS, inject[f] @ state)
        if periodic:
            out[N] = out[0]
        return out

    def pressure(elevation, accel):
        da = np.einsum('cij,j->ci', diff, accel)
        result = np.zeros((N, 4))
        result[:, 0] = elevation - np.sum(da / (POWERS + 1), axis=1)
        result[:, 1:] = da / (POWERS + 1)
        return result

    for step in range(STEPS + 1):
        etas.append(eta.copy())
        profiles.append(native(x))
        if step % 4 == 0:
            acceleration = np.linalg.solve(mass, flux.T @ eta)
            beds.append(pressure(eta, acceleration)[:, 0])
        if step == STEPS:
            break
        next_x = np.linalg.solve(lhs, (mass - DT**2 / 4 * (flux.T @ flux)) @ x + DT * flux.T @ eta)
        next_eta = eta - DT * flux @ ((x + next_x) / 2)
        pressures.append(pressure((eta + next_eta) / 2, (next_x - x) / DT))
        eta, x = next_eta, next_x
    block = dict(first_step=0, eta=np.ascontiguousarray(etas), psi=np.ascontiguousarray(profiles),
                 pressure=np.ascontiguousarray(pressures), bed=np.ascontiguousarray(beds))
    return degrees, block


def run_controls():
    cases = [(p, d, *fixture(p, d)) for p in (False, True) for d in (3, 5, (2, 8), (3, 9))]
    negative = {}
    for periodic, degree, degrees, block in cases:
        if not isinstance(degree, tuple):
            continue
        geometry = 'O' if periodic else 'W'
        left, right = degree
        for cell, face in ((left, left + 1), (right - 1, right - 1)):
            for kind, expected in (('profile', 'horizontal_force'), ('pressure', 'pressure_gradient'),
                                   ('bed', 'saved_bed_pressure'), ('continuity', 'continuity')):
                altered = copy.deepcopy(block)
                delta = SCALE * 1e-3
                if kind == 'profile':
                    altered['psi'][1, face, 2] += delta
                elif kind == 'pressure':
                    altered['pressure'][0, cell, 1] += delta
                    altered['pressure'][0, cell, 2] -= delta
                elif kind == 'bed':
                    altered['bed'][1, cell] += delta
                else:
                    altered['eta'][1, cell] += delta
                checker = check_region.Checker(N, periodic, degrees)
                checker.check(altered)
                report = checker.report()
                local = next(t for t in report['transitions'] if t['mixed_cell'] == cell)
                negative[f'{geometry}_{left}_{right}_{cell}_{kind}'] = bool(
                    not report['passed'] and local['maxima'][expected] > report['limit'])
    positive = {}
    for periodic, degree, degrees, block in cases:
        checker = check_region.Checker(N, periodic, degrees)
        checker.check(block)
        report = checker.report()
        positive[f'{"O" if periodic else "W"}_{degree}'] = report['passed']
    return {'passed': bool(all(negative.values()) and all(positive.values())),
            'positive': positive, 'negative': negative}


if __name__ == '__main__':
    result = run_controls()
    print(json.dumps(result, sort_keys=True))
    sys.exit(0 if result['passed'] else 1)
