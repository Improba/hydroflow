#!/usr/bin/env python3
"""Screen four uniform columns for the frozen two-band point requests."""

from fractions import Fraction
from hashlib import sha256
import json
from pathlib import Path
import sys

import numpy as np

if __package__:
    from . import spacing_controls, spacing_reference as ref, spacing_scoring as scorer
else:
    if __name__ == "__main__":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import spacing_controls
    import spacing_reference as ref
    import spacing_scoring as scorer


FROZEN = "8f23d5a5e645e78b789ef293aa1a6aac65fd8473"
CONTROLS_HASH = "55f307fad18046ff6fe8facdfef89c0b107086e0ed7ee7d040f66631ed25b8a2"


def forms(space):
    """Integrate products of monomials exactly before conversion to binary64."""
    powers = (1, 3, 5)
    b0 = np.array([1, 0, 0], dtype=object)
    b1 = np.array([-1, 1, 0]) * Fraction(1, 2)
    b2 = np.array([3, -10, 7]) * Fraction(1, 8)
    basis = {
        "one": [b0],
        "reduced": [b0, b1 + Fraction(1287, 8870) * b2],
        "cubic": [b0, b1],
        "quintic": [b0, b1, b2],
    }
    if space not in basis:
        raise ValueError("unknown vertical space")
    rows = np.array(basis[space])
    derivative = [[Fraction(i*j, i+j-1) for j in powers] for i in powers]
    product = [[Fraction(1, i+j+1) for j in powers] for i in powers]
    integral = [Fraction(1, i+1) for i in powers]
    exact = (rows @ derivative @ rows.T, rows @ product @ rows.T, rows @ integral)
    return tuple(np.asarray(matrix, dtype=np.float64) for matrix in exact)


def column(space, k):
    derivative, product, integral = forms(space)
    energy = derivative + k[:, None, None]**2 * product
    # f(1) fixes the first coefficient. Stationarity gives the remaining rows.
    coefficients = np.ones((k.size, integral.size))
    if integral.size > 1:
        rhs = -energy[:, 1:, :1]
        coefficients[:, 1:] = np.linalg.solve(energy[:, 1:, 1:], rhs)[:, :, 0]
    inertia = np.einsum("ni,nij,nj->n", coefficients, energy, coefficients)
    pressure = 1 - k**2 * (coefficients @ integral) / inertia
    return 1 / np.sqrt(inertia), pressure


def candidate(space, *, shear=None):
    """Return launch, sampled (eta, q, p) in SI and the corresponding scorer metadata."""
    if not scorer.real_number(shear) or isinstance(shear, np.timedelta64) or shear != 0:
        raise ValueError("explicit numeric zero shear required")
    modes = np.r_[6:36, 72:153]
    k = 2 * np.pi * modes / 512
    amplitudes = []
    for band, center, width in ((k[:30], .25, .0625), (k[30:], 2*np.pi*28/128, .22)):
        weights = np.exp(-(band - center)**2 / (2 * width**2))
        amplitudes.append(.001 * weights / weights.sum())
    eta0 = np.concatenate(amplitudes)
    q0 = eta0 * np.sqrt(np.tanh(k) / k)
    speed, pressure = column(space, k)
    times = np.r_[0., np.arange(960, 1793) / 8]
    # Phase origin at x = 10. Both signs are needed to retain the Airy discharge.
    phase = np.exp(-1j * np.outer(times, k * speed))
    forward = (eta0 + q0 / speed) * phase / 2
    backward = (eta0 - q0 / speed) * phase.conj() / 2
    eta = forward + backward
    q = speed * (forward - backward)
    initial = (eta[0], q[0])
    fields = (eta[1:], q[1:], pressure * eta[1:])
    return initial, fields, dict(times=times[1:], modes=modes, shear=shear)


def discrepancy(key, measured, expected, scale):
    """Compare every complex coefficient or real sample. Disallow broadcasting."""
    measured, expected = np.asarray(measured), np.asarray(expected)
    if (expected.shape != measured.shape or expected.dtype != measured.dtype or
            not np.isfinite(expected).all() or not np.isfinite(measured).all()):
        raise ValueError(f"invalid {key} evidence")
    return float(np.max(np.abs(measured - expected)) / scale)


def launch_errors(initial):
    # Frozen reference gains are normalized separately for each band.
    target = np.hstack([ref.band(short)[3][:2] for short in (False, True)])
    return {key: discrepancy(key, field, ref.A * gain.astype(complex), ref.A)
            for key, field, gain in zip(("eta", "q"), initial, target, strict=True)}


def replay_errors(fields, observed, independent):
    eta, q, p, histories = independent
    if set(histories) != set(scorer.PROBES):
        raise ValueError("incomplete replay probes")
    # H, g and rho equal one. Only the modal inputs still carry the SI scale.
    errors = {f"mode_{key}": discrepancy(key, field, replay, ref.A)
              for key, field, replay in zip(ref.FIELDS, fields, (eta, q, p), strict=True)}
    for probe in scorer.PROBES:
        if set(histories[probe]) != set(scorer.FIELDS):
            raise ValueError(f"incomplete {probe} replay")
        for key in scorer.FIELDS:
            name = f"{probe}_{key}"
            errors[name] = discrepancy(name, observed[probe][key], histories[probe][key], 1.)
    return errors


def controls():
    """Inject defects at launch, in a complex harmonic and at the final probe sample."""
    checks = {}
    for shear in (None, False, "0", np.nan, 1e-30):
        try:
            candidate("one", shear=shear)
        except ValueError:
            continue
        raise ValueError("unsupported shear accepted")
    checks["invalid_shear_refused"] = True
    initial, fields, meta = candidate("one", shear=0.)
    eta0, q0 = initial
    k = 2 * np.pi * meta["modes"] / ref.PERIOD
    retuned = eta0 / np.sqrt(1 + k**2 / 3)
    checks["retuned_q_detected"] = launch_errors((eta0, retuned))["q"] > ref.CHECK
    checks["missing_eta_detected"] = launch_errors((eta0 * 0, q0))["eta"] > ref.CHECK
    observed = scorer.observations(*fields, **meta)
    eta, q, p = fields
    altered = p.copy()
    altered[-1, -1] += 2j * ref.CHECK * ref.A
    left = observed["far"]["left"].copy()
    left[-1] += 2 * ref.CHECK
    faulty = {**observed, "far": {**observed["far"], "left": left}}
    errors = replay_errors(fields, observed, (eta, q, altered, faulty))
    checks["scaled_imaginary_pressure_fault"] = errors["mode_p"] > ref.CHECK
    checks["scaled_far_left_fault"] = ref.CHECK < errors["far_left"] < 3 * ref.CHECK
    try:
        replay_errors(fields, observed, (eta, q, p[:1], observed))
    except ValueError:
        checks["broadcast_refused"] = True
    else:
        checks["broadcast_refused"] = False
    return checks


def preflight():
    path = scorer.REFERENCE.with_name("spacing-controls.json")
    if (sha256(path.read_bytes()).hexdigest() != CONTROLS_HASH or
            sha256(scorer.REFERENCE.read_bytes()).hexdigest() != scorer.REFERENCE_HASH):
        raise ValueError("frozen records missing or altered")
    if ref.report()["status"] != "eligible" or spacing_controls.report()["status"] != "verified":
        raise ValueError("reference eligibility or scorer controls failed")


def report():
    scores, errors, launches = {}, {}, {}
    record = {
        "scope": "Uniform vertical error only. No transition or cost measurement.",
        "frozen_protocol": FROZEN,
        "reference_sha256": scorer.REFERENCE_HASH,
        "controls_sha256": CONTROLS_HASH,
        "error_units": "maximum absolute difference in single-band units",
        "check_limit": ref.CHECK,
        "launch_errors": launches, "replay_errors": errors, "scores": scores,
    }
    failures = {}
    try:
        preflight()
        record["controls"] = controls()
        if not all(record["controls"].values()):
            raise ValueError("candidate controls failed")
        if __package__:
            from .spacing_replay import replay
        else:
            from spacing_replay import replay
    except (ImportError, OSError, ValueError, ArithmeticError, np.linalg.LinAlgError) as exc:
        failures["preflight"] = str(exc)
    else:
        for space in scorer.SPACES:
            try:
                with np.errstate(over="raise", divide="raise", invalid="raise"):
                    initial, fields, meta = candidate(space, shear=0.)
                    launches[space] = launch_errors(initial)
                    if max(launches[space].values()) > ref.CHECK:
                        raise ValueError("initial elevation or discharge disagrees with Airy launch")
                    observed = scorer.observations(*fields, **meta)
                    scores[space] = scorer.score_candidate(space, *fields, **meta)
                    errors[space] = replay_errors(fields, observed, replay(space))
            except (ValueError, TypeError, KeyError, ArithmeticError, np.linalg.LinAlgError) as exc:
                failures[space] = str(exc)
    record["failures"] = failures
    record["decision"] = scorer.decide(scores, replay_errors=errors)
    return record


if __name__ == "__main__":
    result = report()
    print(json.dumps(result, indent=2, allow_nan=False, sort_keys=True))
    sys.exit(1 if result["decision"]["status"] == "abstain" else 0)
