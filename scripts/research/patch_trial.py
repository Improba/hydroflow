#!/usr/bin/env python3
"""Measure a pinned U4 solver in isolation. Keep every failure and original warm-up trace."""

import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import struct
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import d1_oracle
import patch_build
import patch_sign


ROOT = patch_build.ROOT
LAYOUTS = ('two', 'four', 'first', 'second')
FILES = ('eta.bin', 'psi.bin', 'gradient.bin', 'flux.bin', 'pressure.bin')


def store(path, item):
    tmp = path.with_suffix('.partial')
    tmp.write_text(json.dumps(item, allow_nan=False, sort_keys=True, indent=2) + '\n')
    tmp.replace(path)


def revision(pin):
    if subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip() != pin:
        raise ValueError('Use the full candidate SHA in its own checkout')
    if subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all'], cwd=ROOT):
        raise ValueError('Dirty candidate checkout')
    patch_build.verify()


def crossing(row):
    """Check execution provenance separately from the frozen physical tolerances."""
    west, east = {'first': (416, 736), 'second': (480, 800)}[row['layout']]
    fine, coarse = (west + 1, west) if row['edge'] == 'west' else (east - 1, east)
    out = row['direction'] == 'out'
    incident = sorted([fine, coarse], reverse=not out)
    evidence = row['transfer']
    s = row['s']
    if s is None:
        expected = (0.5,)
        path = ['missing_profile', 'serialize_magnitude', 'deserialize_magnitude', 'refuse_reentry']
    else:
        expected = (-s / 8, 0.0, s / 12)
        path = ['restrict', 'serialize', 'deserialize', 'reenter']
    return (evidence['face_indices'] == [fine, coarse, fine]
            and evidence['native_orders'] == [4, 2, 4]
            and evidence['incident_faces'] == incident
            and evidence['incident_side'] == ('west' if out else 'east')
            and evidence['incident_leg'] == ('restrict' if incident[0] == fine else 'reenter')
            and evidence['executed_path'] == path
            and struct.unpack('<' + 'd' * len(expected), bytes(evidence['serialized_bytes'])) == expected)


def controls(exe, folder):
    result = {}
    frozen = json.loads((ROOT / patch_build.CONTROL).read_bytes())
    for name in ('disabled', 'transfers'):
        sample = json.loads(subprocess.check_output([exe, name]))
        store(folder / (name + '.json'), sample)
        if name == 'disabled':
            target = frozen['checks']['d1_oracle']['result']['oracle']
            result[name] = d1_oracle.compare(target, sample)
        else:
            result[name] = patch_sign.score(sample)
            result['edge_provenance'] = [crossing(row) for row in sample]
    refusals = []
    for value in ('unknown', '0.5', '-0.5'):
        path = folder / ('refusal-' + value)
        path.mkdir()
        proc = subprocess.run([exe, 'wave', 'W', 'first', value, path], capture_output=True, text=True)
        refusals.append({'input': value, 'exit': proc.returncode, 'stderr': proc.stderr.strip(),
                         'passed': proc.returncode == 1 and 'shear' in proc.stderr.lower()
                         and not proc.stdout and not any(path.iterdir())})
    result['refusals'] = refusals
    result['passed'] = (result['disabled']['passed'] and result['transfers']['passed']
                        and all(result['edge_provenance']) and all(r['passed'] for r in refusals))
    return result


def launch(exe, folder, geometry, layout, baseline=None):
    """Measure invocation through exit. Reading hashes and auditing happen after exit."""
    folder.mkdir()
    cmd = [str(exe), 'wave', geometry, layout, '0', str(folder)]
    # GNU time opens its output before invoking the solver. Keep the trace
    # directory empty until the candidate exclusively creates the fields.
    rss = folder.with_name(folder.name + '.rss')
    load = os.getloadavg()
    start = time.perf_counter_ns()
    proc = subprocess.run(['/usr/bin/time', '-f', '%M', '-o', str(rss), *cmd],
                          text=True, capture_output=True)
    elapsed = time.perf_counter_ns() - start
    (folder / 'stdout.json').write_text(proc.stdout)
    (folder / 'stderr.log').write_text(proc.stderr)
    if proc.returncode:
        raise RuntimeError(f'{geometry}/{layout} exited {proc.returncode}')
    work = json.loads(proc.stdout)
    outputs = {key: patch_build.sha(folder / key) for key in FILES}
    byte_count = sum((folder / key).stat().st_size for key in FILES)
    if byte_count != work['output_bytes']:
        raise ValueError(f'Payload accounting mismatch in {folder.name}')
    result = {'elapsed_ns': elapsed, 'peak_rss_kib': int(rss.read_text()),
              'work': work, 'load': load, 'payload_bytes': byte_count, 'sha256': outputs}
    store(folder / 'receipt.json', result)
    if baseline is not None:
        if outputs != baseline['sha256'] or work != baseline['work']:
            raise ValueError(f'Output changed in {folder.name}, keeping all traces')
        # Remove only the just-created, hash-identical copies. Keep warm-up and all receipts.
        for key in FILES:
            (folder / key).unlink()
    return result


def comparison(rounds, layout, control):
    ratios = [r[layout]['elapsed_ns'] / r[control]['elapsed_ns'] for r in rounds]
    median = statistics.median(ratios)
    return {'paired_ratios': ratios, 'median': median, 'faster': sum(x < 1 for x in ratios),
            'passed': median <= 0.9 and sum(x < 1 for x in ratios) >= 4}


def geometry_run(exe, root, geom, record):
    folder = root / geom
    folder.mkdir()
    baseline, rounds = {}, []
    record.update(warmup=baseline, rounds=rounds)
    for name in LAYOUTS:
        baseline[name] = launch(exe, folder / name, geom, name)
        print(geom, 'warmup', name, flush=True)
    for count in range(5):
        row = {}
        order = LAYOUTS[count % 4:] + LAYOUTS[:count % 4]
        for name in order:
            row[name] = launch(exe, folder / f'{count}-{name}', geom, name, baseline[name])
        rounds.append(row)
        store(folder / f'round-{count}.json', {'order': order, 'runs': row})
        print(geom, count, {k: round(v['elapsed_ns']/1e9, 3) for k, v in row.items()}, flush=True)
    record['order'] = [list(row) for row in rounds]
    record['median_s'] = {
        key: statistics.median(row[key]['elapsed_ns'] for row in rounds) / 1e9 for key in LAYOUTS}
    record['paired'] = {
        key: {ref: comparison(rounds, key, ref) for ref in ('two', 'four')}
        for key in ('first', 'second')}


def audit(root, record):
    from patch_scoring import evaluate_trace
    for geom in ('O', 'W'):
        evidence = record[geom]
        audits = evidence['checks'] = {}
        for layout in LAYOUTS:
            folder = root / geom / layout
            if any(patch_build.sha(folder / name) != expected
                   for name, expected in evidence['warmup'][layout]['sha256'].items()):
                raise ValueError(f'Warm-up trace changed: {geom}/{layout}')
            audits[layout] = evaluate_trace(folder, geom, layout)
            store(folder / 'audit.json', audits[layout])
            print(geom, layout, 'physical checks', audits[layout]['passed'], flush=True)
    coarse = all(record[g]['checks']['two']['passed'] for g in ('O', 'W'))
    record['coarse_qualifies'] = coarse
    record['required_cost_comparisons'] = ('two', 'four') if coarse else ('four',)
    record['physics_passed'] = all(record[g]['checks'][key]['passed']
                                   for g in ('O', 'W') for key in ('four', 'first', 'second'))
    record['timing_thresholds_met'] = all(
        record[g]['paired'][key][ref]['passed']
        for g in ('O', 'W') for key in ('first', 'second') for ref in record['required_cost_comparisons'])
    record['numeric_conditions_met'] = record['physics_passed'] and record['timing_thresholds_met']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pin', required=True)
    parser.add_argument('--cpu', type=int, required=True)
    args = parser.parse_args()
    revision(args.pin)
    os.sched_setaffinity(0, {args.cpu})
    os.environ.update(OPENBLAS_NUM_THREADS='1', OMP_NUM_THREADS='1', MKL_NUM_THREADS='1')
    root = ROOT / '.work' / ('measured-' + args.pin[:12])
    root.mkdir(mode=0o700)
    out = root / 'result.json'
    processor = next(line.split(':', 1)[1].strip() for line in Path('/proc/cpuinfo').read_text().splitlines()
                     if line.startswith('model name'))
    record = {'pin': args.pin, 'baseline': patch_build.BASE, 'complete': False, 'processor': processor,
              'platform': platform.platform(), 'cpu': args.cpu, 'python': platform.python_version(),
              'rust': subprocess.check_output(['rustc', '-V'], text=True).strip(),
              'clock': 'perf_counter_ns around GNU time with RSS, through close and process exit',
              'command': ['python3', '-I', '-B', 'scripts/research/patch_trial.py', *sys.argv[1:]]}
    try:
        exe = patch_build.build()
        record['binary_sha256'] = patch_build.sha(exe)
        record['controls'] = controls(exe, root)
        store(out, record)
        if not record['controls']['passed']:
            raise ValueError('Disabled dispatch, transfer or refusal failed before packet trials')
        for geom in ('O', 'W'):
            record[geom] = {}
            geometry_run(exe, root, geom, record[geom])
            store(out, record)
        audit(root, record)
        revision(args.pin)
        record['complete'] = True
        print('Numeric conditions met:', record['numeric_conditions_met'])
    except Exception as error:
        record['error_type'] = type(error).__name__
        raise
    finally:
        store(out, record)
    return 0 if record['numeric_conditions_met'] else 1


if __name__ == '__main__':
    sys.exit(main())
