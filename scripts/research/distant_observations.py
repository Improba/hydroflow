"""Reconstruct the two Q12-E point observations from periodic native cell saves."""

import numpy as np


N = 8192
PERIOD = 512.0
H = PERIOD / N
ORIGIN = H / 2
LAUNCH = 10.0
A = 0.001  # All three single-band scales have this numerical value in the unit experiment.
FIELDS = ('eta', 'q', 'p')
PROBES = {'near': 100.0, 'far': 170.0}
MODES = np.r_[6:36, 72:153]
K = 2 * np.pi * np.arange(N // 2 + 1) / PERIOD
CELL_AVERAGE = np.sinc(K * H / (2 * np.pi))
SPEED = np.ones_like(K)
SPEED[1:] = np.sqrt(np.tanh(K[1:]) / K[1:])


def _point(spectrum, x):
    """Evaluate cell-origin Fourier amplitudes, already de-averaged and in band units."""
    phase = np.exp(1j * K * (x - ORIGIN))
    # Mean and Nyquist are real and unpaired. The latter interpolates as a cosine.
    phase[-1] = phase[-1].real
    phase[1:-1] *= 2
    values = (spectrum @ phase).real
    directional_q = (spectrum[:, 1] @ (phase / SPEED)).real
    eta = values[:, 0]
    return dict(eta=eta, q=values[:, 1], p=values[:, 2],
                right=(eta + directional_q) / 2, left=(eta - directional_q) / 2)


def observe(block):
    """Return launch-relative native SI mode amplitudes, point histories and endpoint residuals.

    block holds binary64 SI samples in (save, field, cell) order, with eta, q, p in that order.
    Modes include the conjugate partner's amplitude. Each residual is the maximum absolute
    de-averaged coefficient over the block, in the field's single-band units.
    """
    cells = np.asarray(block)
    if (cells.ndim != 3 or cells.shape[1:] != (3, N) or cells.dtype != np.float64
            or not np.isfinite(cells).all()):
        raise ValueError('expected finite float64 saves with shape (B, 3, 8192)')
    with np.errstate(over='raise', invalid='raise', divide='raise'):
        spectrum = np.fft.rfft(cells, axis=-1, norm='forward')
        # Return the native band before dividing by the averaging response.
        launch_phase = 2 * np.exp(1j * K[MODES] * (LAUNCH - ORIGIN))
        modes = tuple(spectrum[:, field, MODES] * launch_phase for field in range(3))
        spectrum /= CELL_AVERAGE * A
        residuals = {
            f'{endpoint}_{name}': float(np.max(abs(spectrum[:, field, index]), initial=0.0))
            for endpoint, index in (('mean', 0), ('nyquist', -1))
            for field, name in enumerate(FIELDS)
        }
        probes = {name: _point(spectrum, x) for name, x in PROBES.items()}
    if (not all(np.isfinite(v).all() for v in modes)
            or not all(np.isfinite(v).all() for row in probes.values() for v in row.values())
            or not all(np.isfinite(v) for v in residuals.values())):
        raise ValueError('nonfinite Fourier observation')
    return modes, probes, residuals


def controls():
    """Check analytic sinusoids, including frequencies outside the scored bands."""
    checks = {}
    tol = 1e-10
    amplitudes = np.array([0.75 + 0.5j, -0.25 + 0.125j, 0.5 - 0.75j])
    edges = H * np.arange(N + 1)
    for j, label in ((31, 'launch_phase'), (1703, 'off_support')):
        k = 2 * np.pi * j / PERIOD
        # Integrate the test wave between cell edges using its antiderivative.
        averages = np.diff(np.exp(1j * k * (edges - LAUNCH))) / (1j * k * H)
        shifts = np.array([0, H / 2])
        shifted = np.exp(-1j * k * shifts[:, None]) * amplitudes
        cells = A * (shifted[:, :, None] * averages).real
        modes, probes, residuals = observe(cells)
        expected_modes = np.zeros((2, 3, len(MODES)), dtype=np.complex128)
        if j in MODES:
            response = 2 * np.sin(k * H / 2) / (k * H)
            expected_modes[:, :, MODES == j] = shifted[:, :, None] * response
        checks[f'{label}_modes'] = bool(np.max(abs(np.stack(modes, axis=1) / A - expected_modes)) <= tol)
        checks[f'{label}_endpoints'] = max(residuals.values()) <= tol
        for name, x in PROBES.items():
            eta, q, p = (shifted * np.exp(1j * k * (x - LAUNCH))).real.T
            directional_q = q * np.sqrt(k / np.tanh(k))
            expected = (eta, q, p, (eta + directional_q) / 2, (eta - directional_q) / 2)
            checks[f'{label}_{name}'] = all(
                np.max(abs(probes[name][field] - value)) <= tol
                for field, value in zip((*FIELDS, 'right', 'left'), expected)
            )

    mean = np.array([0.5, -0.25, 0.75])
    nyquist = np.array([0.125, -0.375, 0.25])
    alternating = np.ones(N)
    alternating[1::2] = -1
    cells = A * (mean[:, None] + nyquist[:, None] * (2 / np.pi) * alternating)
    modes, probes, residuals = observe(cells[None])
    for endpoint, amplitudes in (('mean', mean), ('nyquist', nyquist)):
        checks[endpoint] = all(abs(residuals[f'{endpoint}_{field}'] - abs(a)) <= tol
                               for field, a in zip(FIELDS, amplitudes))
    checks['endpoints_outside_band'] = all(np.max(abs(m)) / A <= tol for m in modes)
    # Both specified probes sit on cell edges, where the Nyquist cosine vanishes.
    expected = (*mean, (mean[0] + mean[1]) / 2, (mean[0] - mean[1]) / 2)
    checks['mean_at_probes'] = all(
        abs(row[field][0] - value) <= tol for row in probes.values()
        for field, value in zip((*FIELDS, 'right', 'left'), expected)
    )
    # At the first cell centre the Nyquist cosine is one. Check its weight there as well.
    isolated = np.zeros((1, 3, len(K)), dtype=np.complex128)
    isolated[0, :, -1] = nyquist
    centre = _point(isolated, ORIGIN)
    q_over_c = nyquist[1] * np.sqrt(np.pi / H / np.tanh(np.pi / H))
    expected = (*nyquist, (nyquist[0] + q_over_c) / 2, (nyquist[0] - q_over_c) / 2)
    checks['nyquist_once'] = all(abs(centre[field][0] - value) <= tol
                                 for field, value in zip((*FIELDS, 'right', 'left'), expected))
    return checks
