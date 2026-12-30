#!/usr/bin/env python3
"""Score the uniform column prototype against the frozen U2 reference."""

import argparse
import copy
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import sys
import time
import tomllib
import tracemalloc
import types


ROOT = Path(__file__).resolve().parents[2]
RUNNER = 'scripts/research/measure_modes.py'
CANDIDATE = 'scripts/research/column_mode.py'
GENERATOR = 'scripts/research/vertical_reference.py'
INPUT = 'validation/references/vertical-modes.toml'
REFERENCE = 'validation/reports/research/vertical-reference.json'
U2_SHA256 = {
    'docs/science/vertical-closure.md': '08143f5832ff72194c0feeff94167a7f47ca69edb619a8252d902ffb15310e79',
    'docs/science/vertical-protocol.md': 'b523e3db7bf6706fd22104ed93f02ace3b614209ba985cbdc2770dc8aca12612',
    INPUT: '84e36be5efb33a0f5e6c86b0cfb4e5290463539903919fb48de4cf2e25e7d083',
    GENERATOR: 'b51048bc67cfa369555c048a543657973e2cbc2b3e1faa0b16ac405c50b2ffd2',
    REFERENCE: '2b0cda9618e4a4c23afb3b1ae9f2319acf78bed0add45519af203c95eb618b38',
}
NEGATIVE_CONTROLS = ('erase-sign', 'hydrostatic', 'shared-bias')
REFERENCE_METADATA = ('schema_version', 'scope', 'source', 'baseline_commit', 'input_sha256',
                      'generator_sha256', 'normalization', 'sampling', 'residual_scaling', 'limits')
COMPARISONS = {0: 'D1 hydrostatic', -1: 'linear SGN'}
CELLS = 128
BATCHES = 5
REPEATS = 25
THREAD_VARS = ('OMP_NUM_THREADS', 'OPENBLAS_NUM_THREADS', 'MKL_NUM_THREADS',
               'VECLIB_MAXIMUM_THREADS', 'NUMEXPR_NUM_THREADS')
RESULT_FIELDS = ('omega', 'bed_gain', 'omega_minus', 'k_eff', 'surface_reaction', 'bed_reaction',
                 'residual_max', 'direct_solves')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def git(*args):
    return subprocess.check_output(['git', '-c', 'core.fsmonitor=false', *args], cwd=ROOT)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def sources(args, report):
    head = git('rev-parse', 'HEAD').decode().strip()
    tracked_status = git('status', '--porcelain=v1', '--untracked-files=no').decode().splitlines()
    report.update(head=head, pin=args.pin, tracked_status=tracked_status, source_sha256={})
    if args.all:
        require(args.pin == head, 'The pin must equal the full checkout HEAD')
        require(not tracked_status, 'Reserved replay requires a clean tracked checkout')
    contents = {}
    for path in (*U2_SHA256, RUNNER, CANDIDATE):
        contents[path] = (ROOT / path).read_bytes()
        digest = sha256(contents[path])
        report['source_sha256'][path] = digest
        if path in U2_SHA256:
            require(digest == U2_SHA256[path], f'Frozen U2 digest mismatch: {path}')
        if args.all:
            require(digest == sha256(git('show', f'{head}:{path}')), f'Pinned source mismatch: {path}')
    return contents


def agrees(actual, expected, limit):
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, dict):
        return (actual.keys() == expected.keys()
                and all(agrees(actual[key], value, limit) for key, value in expected.items()))
    if isinstance(expected, list):
        return len(actual) == len(expected) and all(agrees(a, e, limit) for a, e in zip(actual, expected))
    if isinstance(expected, float):
        return math.isclose(actual, expected, rel_tol=0.0, abs_tol=limit)
    return actual == expected


def replay_references(contents, protocol, record):
    frozen = json.loads(contents[REFERENCE])
    require(frozen['input_sha256'] == sha256(contents[INPUT]), 'Input digest disagrees with U2 record')
    require(frozen['generator_sha256'] == sha256(contents[GENERATOR]),
            'Generator digest disagrees with U2 record')
    require(frozen['baseline_commit'] == protocol['baseline_commit'], 'U2 baseline disagrees with input')
    for name in (*NEGATIVE_CONTROLS, None):
        command = ['python3', '-I', '-B', GENERATOR]
        if name is not None:
            command.extend(('--control', name))
        result = subprocess.run([sys.executable, *command[1:]], cwd=ROOT, capture_output=True, check=False)
        invocation = {'command': command, 'exit_code': result.returncode, 'stderr': result.stderr.decode()}
        record[name or 'reference'] = invocation
        try:
            replayed = json.loads(result.stdout)
        except ValueError:
            invocation['stdout'] = result.stdout.decode(errors='replace')
            raise
        invocation['result'] = replayed
        if name is None:
            expected = frozen
            require(result.returncode == 0 and replayed['accepted'] is True, 'Reference replay failed')
        else:
            control = next(item for item in frozen['negative_controls'] if item['control'] == name)
            expected = {key: frozen[key] for key in REFERENCE_METADATA}
            expected.update(accepted=False, negative_control=control)
            refused = replayed['negative_control']['expected_failure_observed'] is True
            require(result.returncode == 1 and refused, f'Adverse control failed: {name}')
        require(agrees(replayed, expected, protocol['residual_limit']),
                f'U2 replay differs: {name or "reference"}')
    return frozen['cases']


def cpu_model():
    if sys.platform == 'linux':
        try:
            with Path('/proc/cpuinfo').open() as details:
                for line in details:
                    field, _, value = line.partition(':')
                    if field.strip() == 'model name':
                        return value.strip()
        except OSError:
            pass
    return platform.processor()


def prepare_cpu():
    settings = {'thread_environment': dict.fromkeys(THREAD_VARS, '1'), 'python_threads': 1}
    os.environ.update(settings['thread_environment'])
    allowed = sorted(os.sched_getaffinity(0))
    os.sched_setaffinity(0, {allowed[0]})
    settings['cpu_affinity'] = sorted(os.sched_getaffinity(0))
    require(len(settings['cpu_affinity']) == 1, 'Expected one logical CPU')
    return settings


def load_solver(source):
    # Execute the verified bytes directly. Isolated Python omits the script directory from sys.path.
    module = types.ModuleType('column_mode')
    module.__file__ = str(ROOT / CANDIDATE)
    sys.modules[module.__name__] = module
    exec(compile(source, module.__file__, 'exec'), module.__dict__)
    return module.solve


def finite_number(value):
    return type(value) in (float, int) and math.isfinite(value)


def diagnostic_value(value):
    if value is None or finite_number(value):
        return value
    return repr(value)


def balance(*terms):
    return abs(math.fsum(terms)) / max(1.0, math.fsum(map(abs, terms)))


def check_modes(values, k, s, order, cells):
    omega, gain, minus, k_eff, surface, bed, residual, direct = (values[key] for key in RESULT_FIELDS)
    require(all(finite_number(value) for value in (omega, gain, minus, k_eff, residual)),
            'Expected finite real outputs, both roots, effective wavenumber and residual')
    require(type(direct) is int and direct >= 0, 'Invalid direct solve count')
    require(k_eff > 0.0 and residual >= 0.0, 'Invalid effective wavenumber or residual')
    if cells == 0:
        expected_k = k
    else:
        kh = math.tau / cells
        expected_k = k * math.sin(kh) / kh
    identities = {'reported_maximum': residual, 'symbol_absolute_error': abs(k_eff - expected_k)}
    if order in COMPARISONS:
        target = k_eff if order == 0 else k_eff / math.sqrt(1.0 + k_eff * k_eff / 3.0)
        bed_target = 1.0 if order == 0 else 1.0 - target * target / 2.0
        identities.update(control_frequency_absolute_error=abs(omega - target),
                          control_pressure_absolute_error=abs(gain - bed_target),
                          control_minus_absolute_error=abs(minus + target))
        branch = omega > 0.0 > minus
    else:
        require(finite_number(surface) and finite_number(bed) and surface > 0.0,
                'Expected finite reactions with a positive surface reaction')
        c_plus, c_minus = (omega / k_eff - s / 2.0, minus / k_eff - s / 2.0)
        branch = c_plus > 0.0 > c_minus
        identities.update(plus_dispersion=balance(surface * c_plus**2, s * c_plus, -1.0),
                          minus_dispersion=balance(surface * c_minus**2, s * c_minus, -1.0),
                          pressure_reconstruction_absolute_error=abs(gain - (c_plus + s) * bed * c_plus))
    return branch, identities


def score(solve, case, order, cells, protocol):
    k, s = case['k'], case['s']
    row = {key: case[key] for key in ('suite', 'k', 's')}
    row.update(reference={key: case[key] for key in ('omega', 'bed_gain')}, accepted=False)
    if order in COMPARISONS:
        row['profile'] = 'missing-profile control' if s else 'still water'
    try:
        values = solve(k, s, order, cells)
        row['prediction'] = {key: diagnostic_value(values[key]) for key in RESULT_FIELDS if key in values}
        omega, gain = values['omega'], values['bed_gain']
        if finite_number(omega) and finite_number(gain):
            phase = abs(omega - case['omega']) * protocol['time_pi'] / 2.0
            pressure = abs(gain - case['bed_gain'])
            require(finite_number(phase) and finite_number(pressure), 'Nonfinite physical error')
            row.update(phase_error_cycles=phase, bed_gain_absolute_error=pressure,
                       phase_pass=phase <= protocol['phase_limit_cycles'],
                       pressure_pass=pressure <= protocol['pressure_limit'])
        branch, identities = check_modes(values, k, s, order, cells)
        require(all(finite_number(value) for value in identities.values()), 'Nonfinite numerical identity')
        identity_pass = max(identities.values()) <= protocol['residual_limit']
        row.update(identities=identities, identity_pass=identity_pass, branch_pass=branch,
                   accepted=branch and identity_pass and row['phase_pass'] and row['pressure_pass'])
    except Exception as error:
        row['error'] = exception_record(error)
    return row


def exception_record(error):
    return {'type': type(error).__name__, 'message': str(error)}


def summarize(rows, key):
    values = [row[key] for row in rows if key in row]
    return {'maximum': max(values, default=None), 'rows_with_value': len(values)}


def configuration(solve, cases, order, cells, protocol):
    rows = [score(solve, case, order, cells, protocol) for case in cases]
    solves = [row.get('prediction', {}).get('direct_solves') for row in rows]
    counted = [count for count in solves if type(count) is int and count >= 0]
    return {'order': order, 'cells': cells, 'name': COMPARISONS.get(order, 'uniform column'),
            'accepted': all(row['accepted'] for row in rows), 'rows': rows,
            'phase_error_cycles': summarize(rows, 'phase_error_cycles'),
            'bed_gain_absolute_error': summarize(rows, 'bed_gain_absolute_error'),
            'direct_solves_per_suite': sum(counted) if len(counted) == len(rows) else None,
            'rows_with_direct_solve_count': len(counted)}


def missing_sign(solve, order, cells):
    outcome = {'k': 1.0, 'abs_s': 0.5, 'provided_s': None, 'order': order, 'cells': cells, 'accepted': False}
    try:
        values = solve(1.0, None, order, cells)
        outcome['unexpected_prediction'] = repr(values)
    except Exception as error:
        outcome['response'] = exception_record(error)
        describes_sign = re.search(r'sign|shear', str(error), re.IGNORECASE) is not None
        outcome['accepted'] = isinstance(error, ValueError) and describes_sign
    return outcome


def timing_pass(solve, cases, order, repeats):
    errors = []
    start = time.perf_counter_ns()
    for repeat in range(repeats):
        for case in cases:
            try:
                solve(case['k'], case['s'], order, CELLS)
            except Exception as error:
                errors.append({'repeat': repeat + 1, 'k': case['k'], 's': case['s'],
                               **exception_record(error)})
    return {'elapsed_ns': time.perf_counter_ns() - start, 'errors': errors}


def measure_cost(solve, cases, order, direct_solves):
    warmup = timing_pass(solve, cases, order, 1)
    batches = [timing_pass(solve, cases, order, REPEATS) for _ in range(BATCHES)]
    storage = []
    for case in cases:
        measurement = {key: case[key] for key in ('suite', 'k', 's')}
        try:
            tracemalloc.start()
            baseline, _ = tracemalloc.get_traced_memory()
            tracemalloc.reset_peak()
            prediction = solve(case['k'], case['s'], order, CELLS)
            _, peak = tracemalloc.get_traced_memory()
            measurement['peak_bytes'] = peak - baseline
            del prediction
        except Exception as error:
            measurement['error'] = exception_record(error)
        finally:
            tracemalloc.stop()
        storage.append(measurement)
    complete = not warmup['errors'] and all(not batch['errors'] for batch in batches)
    complete = complete and all('peak_bytes' in row for row in storage) and direct_solves is not None
    times = [batch['elapsed_ns'] for batch in batches]
    seconds_per_batch = statistics.median(times) / 1e9
    return {'complete': complete, 'warmup_suite_repeats': 1, 'warmup': warmup, 'batches': batches,
            'repeats_per_batch': REPEATS, 'row_count': len(cases), 'calls_per_batch': REPEATS * len(cases),
            'median_batch_seconds': seconds_per_batch,
            'median_seconds_per_call': seconds_per_batch / (REPEATS * len(cases)),
            'direct_solves_per_batch': None if direct_solves is None else direct_solves * REPEATS,
            'storage': storage, 'suite_maximum_peak_python_bytes': summarize(storage, 'peak_bytes'),
            'pressure_iterations': {'count': 0, 'reason': 'Direct solve or explicit control'},
            'transfers': {'count': 0, 'reason': 'In-process CPU evaluation'},
            'estimator_calls': {'count': 0, 'reason': 'Fixed orders and grids'}}


def lowest_orders(configurations, cases):
    columns = [item for item in configurations if item['order'] > 0]
    by_case = []
    for index, case in enumerate(cases):
        lowest = min((item['order'] for item in columns if item['rows'][index]['accepted']), default=None)
        by_case.append({**{key: case[key] for key in ('suite', 'k', 's')}, 'lowest_order': lowest})
    fixed = min((item['order'] for item in columns if item['accepted']), default=None)
    return {'by_case': by_case, 'lowest_fixed_order': fixed}


def sweep(solve, cases, config_128, protocol):
    configurations = [configuration(solve, cases, 8, cells, protocol) for cells in (32, 64)]
    configurations.append(copy.deepcopy(config_128))
    for item in configurations:
        for row, base in zip(item['rows'], config_128['rows']):
            values = row.get('prediction', {})
            baseline = base.get('prediction', {})
            deltas = {}
            for field in ('omega', 'bed_gain', 'k_eff'):
                if finite_number(values.get(field)) and finite_number(baseline.get(field)):
                    deltas[field] = abs(values[field] - baseline[field])
            if 'omega' in deltas:
                deltas['phase_cycles'] = deltas['omega'] * protocol['time_pi'] / 2.0
            row['absolute_differences_from_128_cells'] = deltas
    return configurations


def run_trial(solve, cases, protocol, report):
    orders = protocol['orders']
    report['missing_sign'] = [missing_sign(solve, order, cells)
                              for order, cells in itertools.product(orders, (0, CELLS))]
    continuous = [configuration(solve, cases, order, 0, protocol) for order in (*orders, *COMPARISONS)]
    discrete = [configuration(solve, cases, order, CELLS, protocol) for order in (*orders, *COMPARISONS)]
    report.update(continuous=continuous, cells_128=discrete,
                  horizontal_sweep=sweep(solve, cases, next(item for item in discrete if item['order'] == 8),
                                         protocol),
                  lowest_orders={'continuous': lowest_orders(continuous, cases),
                                 'cells_128': lowest_orders(discrete, cases)})
    matching = [left['order'] for left, right in zip(continuous, discrete)
                if left['order'] > 0 and left['accepted'] and right['accepted']]
    fixed = min(matching, default=None)
    hydrostatic = next(item for item in continuous if item['order'] == 0)
    reduction = all(row.get('identity_pass', False) and row.get('branch_pass', False)
                    for row in hydrostatic['rows'] if row['s'] == 0.0)
    stable = all(row.get('branch_pass', False) for item in continuous + report['horizontal_sweep'] + discrete
                 if item['order'] > 0 for row in item['rows'])
    report['decision_checks'] = {'lowest_fixed_order_across_both_tables': fixed,
                                 'hydrostatic_reduction': reduction, 'stable_modes': stable,
                                 'sign_refused': all(row['accepted'] for row in report['missing_sign'])}
    for item in discrete:
        item['cost'] = measure_cost(solve, cases, item['order'], item['direct_solves_per_suite'])
    fixed_configuration = next((item for item in discrete if item['order'] == fixed), None)
    cost_complete = fixed_configuration is not None and fixed_configuration['cost']['complete']
    report['decision_checks']['qualifying_order_cost_complete'] = cost_complete
    report['candidate_qualifies'] = (report['suite'] == 'all' and fixed is not None and reduction and stable
                                     and report['decision_checks']['sign_refused'] and cost_complete)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    suite = parser.add_mutually_exclusive_group()
    suite.add_argument('--development', action='store_true',
                       help='Score the nine development cases (default)')
    suite.add_argument('--all', action='store_true', help='Score all 15 cases from a clean pinned checkout')
    parser.add_argument('--pin', help='Full commit SHA required for --all')
    args = parser.parse_args()
    python_flags = [flag for flag, enabled in (('-I', sys.flags.isolated), ('-B', sys.dont_write_bytecode))
                    if enabled]
    report = {'schema_version': 1, 'suite': 'all' if args.all else 'development', 'complete': False,
              'command': ['python3', *python_flags, RUNNER, *sys.argv[1:]], 'cwd': '.',
              'machine': {'platform': platform.platform(), 'machine': platform.machine(),
                          'python': sys.version, 'float': repr(sys.float_info)},
              'method': {'phase': 'Exact-in-time bed-frame frequency; no phase wrapping',
                         'horizontal_symbol': 'Centered first derivative, '
                                              'k_eff=k*sin(2*pi/cells)/(2*pi/cells)',
                         'branch': 'Positive intrinsic root, continued from still water. '
                                   'Report both real roots.',
                         'identities': 'Absolute checks except dispersion, '
                                       'scaled by max(1,sum(abs(terms)))',
                         'timing': 'perf_counter_ns; setup and both outputs included in each solve call',
                         'storage': 'Separate tracemalloc peak above baseline per solve, '
                                    'including returned values',
                         'none': 'JSON null indicates no order met the stated limits'}}
    try:
        require(not args.all or re.fullmatch(r'[0-9a-f]{40}', args.pin or ''),
                '--all requires a full --pin SHA')
        require(args.all or args.pin is None, '--pin requires --all')
        report['machine']['processor'] = cpu_model()
        report['machine'].update(prepare_cpu())
        contents = sources(args, report)
        protocol = tomllib.loads(contents[INPUT].decode())
        report['limits'] = {key: protocol[key] for key in ('time_pi', 'phase_limit_cycles', 'pressure_limit',
                                                          'residual_limit')}
        report['reference_replays'] = {}
        frozen = replay_references(contents, protocol, report['reference_replays'])
        cases = [case for case in frozen if args.all or case['suite'] == 'development']
        solve = load_solver(contents[CANDIDATE])
        run_trial(solve, cases, protocol, report)
        report['complete'] = True
    except Exception as error:
        report['error'] = exception_record(error)
    print(json.dumps(report, indent=2, sort_keys=True, allow_nan=False))
    return 0 if report['complete'] else 2


if __name__ == '__main__':
    sys.exit(main())
