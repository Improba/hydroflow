#!/usr/bin/env python3
"""Exercise the frozen scorer with analytical Airy and synthetic inputs only."""

import json
import sys
from copy import deepcopy
from pathlib import Path

import numpy as np

if __package__:
    from . import spacing_scoring as s
else:
    if __name__ == '__main__':
        sys.path.insert(0, str(Path(__file__).resolve().parent))
    import spacing_scoring as s


def refused(operation):
    try:
        operation()
    except (ValueError, FloatingPointError):
        return True
    return False


def clean_inputs():
    k = np.pi * s.MODES / 256
    weights = []
    for sub, center, width in [(k[:30], .25, .0625), (k[30:], 28*np.pi/64, .22)]:
        band = np.exp(-(sub-center)**2 / (2*width**2))
        weights.extend(.001 * band / sum(band))
    speed = np.sqrt(np.tanh(k) / k)
    t = np.arange(120, 224.125, .125)
    eta = weights * np.exp(-1j * np.outer(t, k*speed))
    return (eta, eta * speed, eta / np.cosh(k)), dict(times=t, modes=s.MODES.copy(), shear=0.)


def modal_controls():
    fields, meta = clean_inputs()
    observed = s.observations(*fields, **meta)
    targets = s.reference_histories()
    errors = {name: {k: float(max(abs(row[k]-targets[name][k]))) for k in s.FIELDS}
              for name, row in observed.items()}
    clean = s.score_candidate('one', *fields, **meta)
    checks = {'complete_airy': all(r['passed'] and r['lag_steps'] == 0 for r in clean['probes'].values()),
              'all_histories': all(v <= 1e-10 for row in errors.values() for v in row.values())}
    eta, q, p = fields
    reverse = s.observations(eta, -q, p, **meta)
    checks['split_left_with_signed_q'] = all(
        max(abs(row['left'] - targets[name]['eta'])) < 1e-10 and max(abs(row['right'])) < 1e-10
        for name, row in reverse.items())
    long_only = [field.copy() for field in fields]
    for field in long_only:
        field[:, 30:] = 0
    dropped = s.score_candidate('one', *long_only, **meta)['probes']
    checks['missing_short_history_near'] = not (dropped['near']['gates']['elevation_history'] or
                                                dropped['near']['gates']['pressure_history'])
    checks['long_only_far'] = dropped['far']['passed']
    invalid = p.copy()
    invalid[-1, -1] = np.nan
    checks.update({
        'missing_support': refused(lambda: s.observations(*fields, **{**meta, 'modes': s.MODES[::4]})),
        'reversed_support': refused(lambda: s.observations(*fields, **{**meta, 'modes': s.MODES[::-1]})),
        'wrong_time': refused(lambda: s.observations(*fields, **{**meta, 'times': meta['times']+.125})),
        'short_array': refused(lambda: s.observations(eta[:-1], q, p, **meta)),
        'nonfinite_field': refused(lambda: s.observations(eta, q, invalid, **meta)),
        'invalid_shear': all(refused(lambda: s.observations(*fields, **{**meta, 'shear': v}))
                             for v in [None, False, np.nan, 1e-30, '0']),
    })
    return checks, errors, clean


def passage_controls():
    # Interior, unique signed negative peak. A 2-unit impulse has RMS above 0.05.
    impulse = np.zeros(833)
    impulse[416] = -2
    base = dict(eta=impulse, right=impulse, q=impulse, p=impulse, left=np.zeros(833))

    def score(**fields):
        return s.passage('near', {**base, **fields}, base)

    checks = {}
    for factor, passed in [(0.899, False), (.90, True), (1.10, True), (1.101, False)]:
        checks[f'peak_ratio_{factor}'] = score(right=factor*impulse)['gates']['amplitude'] is passed
    for v, passed in [(.03, True), (.03001, False)]:
        checks[f'left_peak_{v}'] = score(left=np.full(833, v))['gates']['left'] is passed
    for value, passed in [(.10, True), (.10001, False)]:
        depth = impulse.copy()
        depth[40] = value
        result = score(eta=depth)
        checks[f'signed_depth_{value}'] = (result['gates']['depth'] is passed
                                            and result['depth_max_difference_over_A'] == value)
    pressure = score(p=-impulse)
    checks['pressure_sign'] = (pressure['pressure_relative_l2'] == 2 and pressure['gates']['pressure_rms']
                               and not pressure['gates']['pressure_history'])
    for delta, passed in [(.04999, True), (.05001, False)]:
        row = score(p=impulse*(1+delta*np.sqrt(833)/2))
        checks[f'pressure_rms_{delta}'] = (row['gates']['pressure_rms'] is passed and
                                           abs(row['pressure_rms_difference_over_scale']-delta) < 1e-14)
    # Perturb a different time while keeping the original absolute peak and zero lag.
    for gain, should_pass in [(.349, True), (.351, False)]:
        measured = impulse + gain*np.roll(impulse, 40)
        row = score(right=measured, p=measured)
        checks[f'relative_l2_{gain}'] = (row['gates']['elevation_history'] is should_pass and
                                         row['gates']['pressure_history'] is should_pass and
                                         abs(row['elevation_relative_l2']-gain) < 1e-14 and
                                         row['gates']['amplitude'] and row['lag_steps'] == 0)
    for name in s.PROBES:
        for magnitude, passed in ([(5, True), (6, False)] if name == 'near' else [(25, True), (26, False)]):
            for sign in (-1, 1):
                shift = sign*magnitude
                row = s.passage(name, {**base, 'right': np.roll(impulse, shift)}, base)
                checks[f'{name}_lag_{shift}'] = (row['lag_steps'] == shift and row['lag_s'] == shift/8
                                                  and row['gates']['lag'] is passed)
    tied = np.roll(impulse, -5) + np.roll(impulse, 5)
    for key, wave, status in [('zero', impulse*0, 'zero_series'), ('tie', tied, 'tied_maximum'),
                              ('low_edge', np.roll(impulse, -416), 'endpoint'),
                              ('high_edge', np.roll(impulse, 416), 'endpoint')]:
        row = score(right=wave)
        checks[f'lag_{key}'] = row['lag_status'] == status and not row['gates']['lag']
    for key in ('eta', 'p', 'q', 'right'):
        for level in (0., .049):
            checks[f'small_{key}_{level}'] = refused(
                lambda: s.passage('far', base, {**base, key: np.full(833, level)}))
    for key, wave in [('tie', tied), ('edge', np.roll(impulse, 416)),
                      ('too_small', np.linspace(-.19, .18, 833))]:
        checks[f'reference_peak_{key}'] = refused(lambda: s.passage('near', base, {**base, 'right': wave}))
    return checks


def decision_controls(clean):
    scores = {name: {**deepcopy(clean), 'space': name} for name in s.SPACES}
    errors = {name: dict.fromkeys(s.ERROR_KEYS, 1e-10) for name in s.SPACES}

    def fail(name, probe):
        scores[name]['probes'][probe]['depth_max_difference_over_A'] = .11
        scores[name]['probes'][probe]['gates']['depth'] = False
        scores[name]['probes'][probe]['passed'] = False

    def verdict():
        return s.decide(scores, replay_errors=errors)['status']

    checks = {'uniform_one_suffices': verdict() == 'stop'}
    fail('one', 'near')
    fail('quintic', 'near')
    checks['common_two'] = (s.decide(scores, replay_errors=errors)['common_two'] == ['reduced', 'cubic']
                            and verdict() == 'cost_test_warranted')
    fail('cubic', 'near')
    checks['one_common_space_sufficient'] = verdict() == 'cost_test_warranted'
    fail('reduced', 'far')
    checks['different_spaces_stop'] = verdict() == 'stop'
    scores['reduced']['probes']['far'] = deepcopy(clean['probes']['far'])
    fail('one', 'far')
    checks['one_fails_far'] = verdict() == 'stop'
    scores['one']['probes']['far'] = deepcopy(clean['probes']['far'])
    del errors['quintic']['mode_q']
    checks['missing_replay_abstains'] = verdict() == 'abstain'
    for key, value in [('excess', 1.01e-10), ('negative', -1.), ('unknown', np.nan)]:
        errors['quintic']['mode_q'] = value
        checks[f'{key}_replay_abstains'] = verdict() == 'abstain'
    errors['quintic']['mode_q'] = 0.
    del scores['one']['probes']['far']['pressure_relative_l2']
    checks['missing_metric_abstains'] = verdict() == 'abstain'
    scores['one']['probes']['far'] = deepcopy(clean['probes']['far'])
    del scores['reduced']['probes']['near']['gates']['lag']
    checks['missing_gate_abstains'] = verdict() == 'abstain'
    del scores['quintic']
    checks['missing_quintic_abstains'] = verdict() == 'abstain'
    return checks


def report():
    modal, errors, clean = modal_controls()
    controls = {**modal, **passage_controls(), **decision_controls(clean)}
    return {'scope': 'analytical scorer controls only', 'reference_sha256': s.REFERENCE_HASH,
            'airy_history_max_errors_in_wave_units': errors,
            'controls': {k: bool(v) for k, v in controls.items()},
            'status': 'verified' if all(controls.values()) else 'abstain'}


if __name__ == '__main__':
    result = report()
    print(json.dumps(result, indent=2, allow_nan=False, sort_keys=True))
    sys.exit(0 if result['status'] == 'verified' else 1)
