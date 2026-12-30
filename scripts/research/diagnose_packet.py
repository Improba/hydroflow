"""Reconstruct the uniform U4 observations and separate dispersion effects."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_uniform_packet
import patch_reference as ref
from uniform_packet import column, replay


TRIAL = HERE.parents[1] / 'validation/reports/research/patch-trial.json'
TRIAL_HASH = '3aa5a8711220c0fef3ab6c26512484671563e3b69d72285d6234bc3f5be893d6'
REFERENCE_HASH = '901591a1ff5543f0f9898f078ddd5be94ad32b104d885639b4219a588cbe40b4'
KINDS = ('p1-2', 'p1-4', 'p1-8', 'odd-1', 'odd-3', 'odd-5', 'exact')
UNIFORM = {'p1-2': 'two', 'p1-4': 'four'}
SCENARIOS = {
    'full': {},
    'exact_pressure_only': {'exact_pressure': True},
    'exact_wave_only': {'exact_wave': True},
    'exact_time_only': {'midpoint': False},
    'exact_horizontal_only': {'horizontal': False},
    'vertical_only': {'horizontal': False, 'midpoint': False},
}


def digest(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def source_checks(traces):
    if digest(TRIAL) != TRIAL_HASH or digest(Path(ref.__file__)) != REFERENCE_HASH:
        raise ValueError('Frozen packet evidence or reference differs')
    trial = json.loads(TRIAL.read_bytes())
    if traces is not None:
        for geometry in ('O', 'W'):
            for layout in UNIFORM.values():
                for name in ('eta.bin', 'psi.bin', 'pressure.bin'):
                    actual = digest(traces / geometry / layout / name)
                    if actual != trial[geometry]['warmup'][layout]['sha256'][name]:
                        raise ValueError(f'Raw trace mismatch at {geometry}/{layout}/{name}')
    return trial


def relative(observed, expected):
    return float(np.linalg.norm(observed - expected) / np.linalg.norm(expected))


def errors(geometry, kind, scenario, expected):
    observed = replay(geometry, kind, shear=0, **scenario)
    t = expected['time']
    results = {}
    passages = ref.PASSAGES[:2] if geometry == 'O' else ref.PASSAGES
    for name, direction, index, start, end in passages:
        mask = (t >= start) & (t <= end)
        fields = observed[('U', 'D')[index]]
        results[name] = {
            label: relative(fields[key][mask], expected[key][mask, index])
            for label, key in [('directional_eta', direction), ('pressure', 'p')]
        }
    return results


def match_history(geometry, rows, trial):
    maximum = 0.0
    for kind, layout in UNIFORM.items():
        original = trial[geometry]['checks'][layout]['packet']['passages']
        for values, target in zip(rows[kind]['full'].values(), original, strict=True):
            for key, field in [('directional_eta', 'directional_eta'), ('pressure', 'raw_p')]:
                maximum = max(maximum, abs(values[key] - target[field]['relative_l2']))
    if not math.isfinite(maximum) or maximum > 1e-10:
        raise ValueError('Uniform history reconstruction differs from pinned trial')
    return maximum


def mode(kind, k):
    kappa = 2 * math.sin(k * ref.DX / 2) / ref.DX
    r, gain, slope = column(kind, kappa)
    continuum = math.sqrt(k * math.tanh(k))
    spatial = math.sqrt(kappa * math.tanh(kappa))
    vertical = kappa / math.sqrt(r)
    midpoint = 2 * math.atan(vertical * ref.DT / 2) / ref.DT
    return {
        'horizontal_rad': 224 * (continuum - spatial),
        'vertical_rad': 224 * (spatial - vertical),
        'midpoint_rad': 224 * (vertical - midpoint),
        'total_rad': 224 * (continuum - midpoint),
        'bed_gain_error': gain - 1 / math.cosh(k),
        'bed_slope_error': slope - k / math.sinh(k),
    }


def band(kind):
    rows = [mode(kind, float(k)) for k in ref.spectrum()[0]]
    shares = [r['vertical_rad'] / r['total_rad'] for r in rows]
    return {
        'carrier': mode(kind, float(ref.K0)),
        'vertical_fraction_range': [min(shares), max(shares)],
        'max_absolute': {key: max(abs(r[key]) for r in rows) for key in rows[0]},
    }


def short_wave(kind, kappa):
    _, gain, slope = column(kind, kappa)
    return {
        'bed_gain': gain, 'exact_gain': 1 / math.cosh(kappa),
        'bed_slope': slope, 'exact_slope': kappa / math.sinh(kappa),
        'wrong_gain_sign': bool(gain <= 0), 'wrong_slope_sign': bool(slope <= 0),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--traces', type=Path, help='U4 root containing O and W, from the pinned trial')
    args = parser.parse_args()
    trial = source_checks(args.traces)
    verification = check_uniform_packet.verify(column, replay, traces=args.traces)
    report = {
        'scope': 'Retrospective linear uniform diagnostic only. No fixed-patch decision or cost model.',
        'u4_sha256': TRIAL_HASH, 'reference_sha256': REFERENCE_HASH,
        'sources': {name: digest(HERE / name) for name in
                    ('diagnose_packet.py', 'uniform_packet.py', 'check_uniform_packet.py')},
        'raw_digests_checked': 12 if args.traces is not None else 0,
        'verification': verification,
        'band': {kind: band(kind) for kind in KINDS},
        'short_wave_kappa_6': {kind: short_wave(kind, 6.0) for kind in KINDS},
        'relative_l2': {},
        'max_absolute_difference_from_u4_relative_l2': {},
    }
    for geometry in ('O', 'W'):
        expected = ref.probe_reference(geometry)
        rows = {
            kind: {label: errors(geometry, kind, settings, expected)
                   for label, settings in SCENARIOS.items()}
            for kind in KINDS
        }
        report['relative_l2'][geometry] = rows
        report['max_absolute_difference_from_u4_relative_l2'][geometry] = match_history(geometry, rows, trial)
    print(json.dumps(report, allow_nan=False, sort_keys=True, indent=2))
    if not verification['passed']:
        raise SystemExit(1)


if __name__ == '__main__':
    main()
