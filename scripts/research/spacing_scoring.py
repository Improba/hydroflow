"""Frozen two-probe observation, signal gates and comparison decision."""

from hashlib import sha256
from pathlib import Path

import numpy as np

if __package__:
    from . import spacing_reference as ref
else:
    import spacing_reference as ref


SPACES = ('one', 'reduced', 'cubic', 'quintic')
FIELDS = ('eta', 'q', 'p', 'right', 'left')
PROBES = ('near', 'far')
MODES = np.r_[6:36, 72:153]
ERROR_KEYS = {f'mode_{key}' for key in FIELDS[:3]} | {
    f'{probe}_{key}' for probe in PROBES for key in FIELDS
}
GATES = {'amplitude', 'elevation_history', 'lag', 'depth', 'pressure_rms', 'pressure_history', 'left'}
REFERENCE = Path(__file__).resolve().parents[2] / 'validation/reports/research/spacing-reference.json'
REFERENCE_HASH = '3164432a93f06ba927354703de3766eac1d9c1b64bbc441aa15031ba6d986118'


def real_number(value):
    return isinstance(value, (float, int, np.floating, np.integer)) and not isinstance(value, bool)


def observations(eta, q, p, *, times, modes, shear):
    """Positive-mode complex SI amplitudes relative to launch; project to single-band units."""
    if not real_number(shear) or shear != 0:
        raise ValueError('known numeric zero shear required')
    if (np.asarray(times).dtype.kind not in 'if' or np.asarray(modes).dtype.kind not in 'iu' or
            not np.array_equal(times, ref.TIMES) or not np.array_equal(modes, MODES)):
        raise ValueError('unexpected saved times or Fourier support/order')
    fields = [np.asarray(v) for v in (eta, q, p)]
    for field in fields:
        if (field.shape != (ref.TIMES.size, MODES.size) or field.dtype != np.complex128
                or not np.isfinite(field).all()):
            raise ValueError('finite binary64 complex modal histories required')
    eta, q, p = fields
    k = 2 * np.pi * MODES / 512
    speed = np.sqrt(np.tanh(k) / k)
    observed = {}
    with np.errstate(over='raise', invalid='raise', divide='raise'):
        directional_q = q / speed
        for name, distance in ref.DISTANCES.items():
            phase = np.exp(1j * k * distance) / ref.A
            parts = (eta, q, p, (eta + directional_q) / 2, (eta - directional_q) / 2)
            observed[name] = {key: (part @ phase).real for key, part in zip(FIELDS, parts)}
            if not all(np.isfinite(v).all() for v in observed[name].values()):
                raise ValueError('nonfinite observation')
    return observed


def arrival(wave, target):
    """Positive lag means late. Reject zero signals, equal maxima and search endpoints."""
    if not np.any(wave) or not np.any(target):
        return 'zero_series', None
    center = len(target) - 1
    half = len(target) // 2
    corr = np.correlate(wave, target, 'full')[center-half:center+half+1]
    if not np.isfinite(corr).all():
        raise ValueError('nonfinite correlation')
    winners = np.flatnonzero(corr == corr.max())
    if winners.size != 1:
        return 'tied_maximum', None
    steps = int(winners[0]) - half
    return ('endpoint' if abs(steps) == half else 'ok'), steps


def rms(series):
    return np.sqrt(np.mean(np.square(series)))


def passage(name, measured, target):
    """All inputs in wave units. A malformed or ineligible input raises, never counts as a miss."""
    if name not in PROBES:
        raise ValueError('unknown probe')
    for row in (measured, target):
        if set(row) != set(FIELDS) or any(np.shape(v) != ref.TIMES.shape or
                np.asarray(v).dtype != np.float64 or not np.isfinite(v).all() for v in row.values()):
            raise ValueError('incomplete or invalid observations')
    wave, expected = measured['right'], target['right']
    with np.errstate(over='raise', divide='raise', invalid='raise'):
        if min(rms(target[field]) for field in ('eta', 'q', 'p', 'right')) < 0.05:
            raise ValueError('small reference denominator')
        peaks = np.flatnonzero(abs(expected) == max(abs(expected)))
        if (len(peaks) != 1 or peaks[0] in (0, len(expected)-1) or abs(expected[peaks[0]]) < 0.2
                or arrival(expected, expected) != ('ok', 0)):
            raise ValueError('ineligible reference arrival')
        status, steps = arrival(wave, expected)
        seconds = None if steps is None else steps * ref.STEP
        carrier = ref.SHORT if name == 'near' else ref.LONG
        cycles = None if seconds is None else float(seconds * ref.frequency(carrier) / (2*np.pi))
        ratio = max(abs(wave)) / max(abs(expected))
        eta_error = rms(wave - expected) / rms(expected)
        # The constant still depth cancels when subtracting the two signed maxima.
        depth = abs(max(measured['eta']) - max(target['eta']))
        pressure = measured['p']
        pressure_rms = abs(rms(pressure) - rms(target['p']))
        pressure_error = rms(pressure - target['p']) / rms(target['p'])
        left = max(abs(measured['left']))
    metrics = {'amplitude_ratio': ratio, 'elevation_relative_l2': eta_error,
               'lag_status': status, 'lag_steps': steps, 'lag_s': seconds, 'lag_cycles': cycles,
               'depth_max_difference_over_A': depth, 'pressure_rms_difference_over_scale': pressure_rms,
               'pressure_relative_l2': pressure_error, 'left_peak_over_A': left}
    gates = signal_gates(name, metrics)
    return {**metrics, 'gates': gates, 'passed': all(gates.values())}


def signal_gates(name, metrics):
    bounds = {
        'amplitude': ('amplitude_ratio', .90, 1.10), 'elevation_history': ('elevation_relative_l2', 0, .35),
        'depth': ('depth_max_difference_over_A', 0, .10), 'left': ('left_peak_over_A', 0, .03),
        'pressure_rms': ('pressure_rms_difference_over_scale', 0, .05),
        'pressure_history': ('pressure_relative_l2', 0, .35),
    }
    gates = {}
    for gate, (key, lower, upper) in bounds.items():
        value = metrics.get(key)
        if not real_number(value) or not np.isfinite(value) or value < 0:
            raise ValueError('missing or invalid signal metric')
        gates[gate] = bool(lower <= value <= upper)
    status = metrics['lag_status']
    steps, seconds, cycles = (metrics[k] for k in ('lag_steps', 'lag_s', 'lag_cycles'))
    if status in ('zero_series', 'tied_maximum') and steps is None and seconds is None and cycles is None:
        gates['lag'] = False
    else:
        if (type(steps) is not int or abs(steps) > 416 or
                status != ('endpoint' if abs(steps) == 416 else 'ok') or
                not real_number(seconds) or seconds != steps * ref.STEP or not real_number(cycles)):
            raise ValueError('invalid lag evidence')
        carrier = ref.SHORT if name == 'near' else ref.LONG
        if cycles != seconds * ref.frequency(carrier) / (2*np.pi):
            raise ValueError('inconsistent lag cycles')
        gates['lag'] = bool(status == 'ok' and abs(cycles) <= 1/8)
    return gates


def reference_histories():
    if sha256(REFERENCE.read_bytes()).hexdigest() != REFERENCE_HASH:
        raise ValueError('eligible reference record differs from frozen record')
    output = {}
    for name, distance in ref.DISTANCES.items():
        eta, q, pressure = sum(ref.probes(ref.band(short), distance) for short in (False, True))
        output[name] = dict(eta=eta, q=q, p=pressure, right=eta, left=np.zeros_like(eta))
    return output


def score_candidate(space, eta, q, p, *, times, modes, shear):
    if space not in SPACES:
        raise ValueError('unknown space')
    measured = observations(eta, q, p, times=times, modes=modes, shear=shear)
    reference = reference_histories()
    return {'space': space, 'probes': {name: passage(name, measured[name], reference[name])
                                       for name in PROBES}}


def decide(scores, *, replay_errors):
    """Require all four scored outcomes and independent scaled replay errors, including the control."""
    def abstain(reason):
        return {'status': 'abstain', 'reason': reason, 'common_two': []}

    if not all(isinstance(d, dict) and set(d) == set(SPACES) for d in (scores, replay_errors)):
        return abstain('incomplete comparison')
    passes = {}
    for name in SPACES:
        errors, score = replay_errors[name], scores[name]
        if (not isinstance(errors, dict) or set(errors) != ERROR_KEYS or
                not all(real_number(v) and 0 <= v <= ref.CHECK for v in errors.values())):
            return abstain('missing or inconsistent replay')
        if (not isinstance(score, dict) or score.get('space') != name or
                not isinstance(score.get('probes'), dict) or set(score['probes']) != set(PROBES)):
            return abstain('incomplete probe scores')
        passes[name] = {}
        for probe, row in score['probes'].items():
            gates = row.get('gates') if isinstance(row, dict) else None
            if (not isinstance(gates, dict) or set(gates) != GATES or
                    not all(isinstance(g, bool) for g in gates.values()) or
                    row.get('passed') is not all(gates.values())):
                return abstain('inconsistent probe gates')
            try:
                if gates != signal_gates(probe, row):
                    return abstain('probe gates disagree with saved metrics')
            except (KeyError, ValueError):
                return abstain('missing or invalid probe metrics')
            passes[name][probe] = row['passed']
    common = [name for name in ('reduced', 'cubic') if all(passes[name].values())]
    positive = not passes['one']['near'] and passes['one']['far'] and bool(common)
    return {'status': 'cost_test_warranted' if positive else 'stop', 'common_two': common,
            'probe_passes': passes}
