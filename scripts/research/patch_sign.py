#!/usr/bin/env python3
"""Check U4 transfer sentinels independently of the numerical implementation."""

import argparse
import copy
import itertools
import json
import math
import sys
from pathlib import Path

if __package__:
    from .vertical_reference import reference
else:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from vertical_reference import reference


SHEARS = (-0.5, 0.5, None, 0.0)
KEYS = list(itertools.product(('first', 'second'), ('west', 'east'), ('out', 'back'), SHEARS))


def finite(x):
    return type(x) in (float, int) and math.isfinite(x)


def layers(s, order):
    return [s * ((index + 0.5) / order - 0.5) for index in range(order)]


def profiles(s, sample):
    """Check layer averages and recover the exact linear-profile moment from their slope."""
    names = (('before', 4), ('coarse', 2), ('after', 4))
    if s is None:
        return all(sample[key] is None for key, _ in names) and sample['serialized_moment'] is None
    archived = sample['serialized_moment']
    if not finite(archived) or abs(archived - s / 12) > 1e-12:
        return False
    for name, n in names:
        values = sample[name]
        if not isinstance(values, list) or len(values) != n or not all(map(finite, values)):
            return False
        if max(abs(x - y) for x, y in zip(values, layers(s, n))) > 1e-12:
            return False
        # A linear profile averaged on equal layers has its exact value at each midpoint.
        # The omitted within-layer second moment is 1/(12 n²) for unit depth.
        recovered = math.fsum(x * z for x, z in zip(values, layers(1.0, n))) / (n - 1/n)
        if abs(recovered - s / 12) > 1e-12 or abs(math.fsum(values) / n) > 1e-12:
            return False
    return True


def classify(s, sample):
    """Test either a verified signed prediction or a refusal outside known zero."""
    refused = sample['refused']
    if type(refused) is not bool:
        raise ValueError('Refusal must be explicit')
    moment = sample['moment']
    omega = sample['omega']
    gain = sample['bed_gain']
    result = {'passed': False, 'refused': refused}
    result['profiles_match'] = profiles(s, sample)
    if s is None:
        result['passed'] = refused and moment is None and omega is None and gain is None
        return result
    if not finite(moment):
        return result
    result['moment_error'] = abs(moment - s / 12)
    if refused:
        result['passed'] = s != 0 and result['moment_error'] <= 1e-12 and omega is None and gain is None
        return result
    if not finite(omega) or not finite(gain):
        return result
    exact_omega, exact_gain = reference(1, s)
    result['phase_cycles'] = 4 * abs(omega - exact_omega)
    result['pressure_error'] = abs(gain - exact_gain)
    result['passed'] = (
        result['moment_error'] <= 1e-12 and result['phase_cycles'] <= 1/8
        and result['pressure_error'] <= 0.05
    )
    return result


def score(rows):
    if not isinstance(rows, list) or len(rows) != len(KEYS):
        raise ValueError('Expected exactly one sample per edge, direction and signed input')
    results = []
    remaining = set(KEYS)
    for row in rows:
        key = tuple(row[name] for name in ('layout', 'edge', 'direction', 's'))
        if (key[-1] is not None and not finite(key[-1])) or key not in remaining:
            raise ValueError('Unexpected or duplicate sentinel key')
        remaining.remove(key)
        test = classify(key[-1], row)
        test['passed'] = test['passed'] and test['profiles_match']
        results.append({'key': key, **test})
    return {'passed': not remaining and all(r['passed'] for r in results), 'rows': results}


def controls():
    clean = []
    for layout, edge, direction, s in KEYS:
        omega, gain = (None, None) if s is None else reference(1, s)
        clean.append(dict(layout=layout, edge=edge, direction=direction, s=s,
                          moment=None if s is None else s/12, refused=s is None,
                          serialized_moment=None if s is None else s / 12,
                          before=None if s is None else layers(s, 4),
                          coarse=None if s is None else layers(s, 2),
                          after=None if s is None else layers(s, 4),
                          omega=omega, bed_gain=gain))
    assert clean[0]['s'] == -0.5 and clean[2]['s'] is None
    refusal = copy.deepcopy(clean)
    for item in refusal:
        if item['s'] != 0:
            item.update(refused=True, omega=None, bed_gain=None)
    erased = copy.deepcopy(clean)
    omega, gain = reference(1, 0.5)
    erased[0].update(moment=0.5/12, omega=omega, bed_gain=gain)
    missing = copy.deepcopy(clean)
    missing[2].update(refused=False, omega=omega, bed_gain=gain)
    all_refused = copy.deepcopy(refusal)
    all_refused[3].update(refused=True, omega=None, bed_gain=None)
    stale = copy.deepcopy(clean)
    stale[0]['after'] = layers(0.5, 4)
    bad = score(erased)
    checks = {'clean': score(clean)['passed'], 'bounded_refusal': score(refusal)['passed'],
              'erased_rejected': not bad['passed'] and bad['rows'][0]['phase_cycles'] > 1/8,
              'swapped_layers_rejected': not score(stale)['passed'],
              'unknown_rejected': not score(missing)['passed'],
              'silent_zero_rejected': not score(all_refused)['passed']}
    return {'passed': all(checks.values()), 'checks': checks, 'sign_error': bad['rows'][0]}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', type=Path)
    args = parser.parse_args()
    try:
        report = score(json.loads(args.candidate.read_text())) if args.candidate else controls()
        print(json.dumps(report, indent=2, allow_nan=False))
        sys.exit(0 if report['passed'] else 1)
    except (ValueError, KeyError, TypeError, OSError, OverflowError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(2)
