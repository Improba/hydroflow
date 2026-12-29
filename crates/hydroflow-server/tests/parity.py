#!/usr/bin/env python3
"""Exercise CLI and HTTP parity and replay from a copied archive."""
import datetime
import hashlib
import importlib.util
import json
import os
import platform
import select
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BIN = (ROOT / sys.argv[1]).resolve()
CLI = BIN / 'hydroflow'
helper = ROOT / 'crates/hydroflow-cli/tests/parity_cli.py'
spec = importlib.util.spec_from_file_location('cli_controls', helper)
cli_controls = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cli_controls)
SERVER = BIN / 'hydroflow-server'


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(*args):
    return cli_controls.command(CLI, *args)


def request(base, path, body=None):
    data = None if body is None else json.dumps(body).encode()
    headers = {} if data is None else {'Content-Type': 'application/json'}
    req = urllib.request.Request(base + path, data=data, headers=headers)
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    with opener.open(req, timeout=30) as r:
        return json.load(r)


def terminal(base, study):
    launch = request(base, '/api/v1/runs', study)
    run_id = launch['run_id']
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        manifest = request(base, '/api/v1/runs/' + run_id)['manifest']
        if manifest['state'] not in ('queued', 'running'):
            require(manifest['state'] == 'completed', f'API run failed: {manifest}')
            return launch, manifest
        time.sleep(0.05)
    raise AssertionError('API run timed out')


def verify_archive(root, manifest):
    archive = root / manifest['run_id']
    stored = json.loads((archive / 'manifest.json').read_text())
    require(stored == manifest, 'manifest differs from archive')
    require(digest(archive / 'study.resolved.json') == manifest['resolved_study_sha256'],
            'study hash mismatch')
    fields = {}
    for item in manifest['artefacts']:
        path = archive / item['path']
        require(path.is_file() and path.stat().st_size == item['size_bytes'],
                f'missing or wrong size: {path}')
        require(digest(path) == item['sha256'], f'file hash mismatch: {path}')
        if item['kind'] == 'field':
            fields[item['path']] = item['sha256']
    require(fields, 'no field artefacts')
    return fields


def equivalent(left, right):
    a, b = dict(left), dict(right)
    for key in ('run_id', 'timestamps'):
        del a[key]
        del b[key]
    return a == b


def check_comparison(comparison, expected):
    require(comparison['frame_count'] > 0 and comparison['variables'], 'empty comparison')
    for item in comparison['variables']:
        require(item['max_absolute_difference'] == expected, f'comparison differs: {item}')
        require(item['mean_absolute_difference'] == expected, f'comparison differs: {item}')
        require(item['signed_bias'] == expected, f'comparison differs: {item}')


def main():
    start = time.monotonic()
    work = ROOT / '.work'
    work.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='parity-', dir=work) as tmp:
        tmp = Path(tmp)
        source = tmp / 'source.json'
        source.write_bytes((ROOT / 'crates/hydroflow-model/examples/dummy.json').read_bytes())
        study = json.loads(source.read_text())
        runs = tmp / 'runs'
        validated_cli = command('validate', source)
        require(validated_cli == study, 'CLI validation differs')
        require(command('--root', runs, 'list') == [], 'initial list is not empty')
        cli = command('--root', runs, 'run', source)
        require(cli['state'] == 'completed', 'CLI run did not complete')
        require(command('--root', runs, 'inspect', cli['run_id']) == cli, 'CLI inspection differs')
        server = subprocess.Popen([str(SERVER), '--root', str(runs), '--port', '0'],
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                  env={**os.environ, 'HYDROFLOW_LOT': 'd0-10'})
        try:
            ready, _, _ = select.select([server.stdout], [], [], 10)
            require(ready, 'server did not start')
            base = server.stdout.readline().strip()
            require(base.startswith('http://127.0.0.1:'), f'invalid server address: {base}')
            validated_api = request(base, '/api/v1/studies/validate', study)
            launched, api = terminal(base, study)
            require(validated_api['resolved_study_sha256'] == cli['resolved_study_sha256'], 'validation hash')
            require(launched['resolved_study_sha256'] == cli['resolved_study_sha256'], 'launch hash')
            require(cli['run_id'] != api['run_id'], 'CLI and API run IDs are identical')
            require(equivalent(cli, api), 'whole manifests differ beyond ID and timestamps')
            fields = verify_archive(runs, cli)
            require(fields == verify_archive(runs, api), 'CLI/API field hashes differ')
            listed = request(base, '/api/v1/runs/list', {})['runs']
            require({cli['run_id'], api['run_id']} <= {x['run_id'] for x in listed}, 'API list missing runs')
            require({cli['run_id'], api['run_id']} <=
                    {x['run_id'] for x in command('--root', runs, 'list')}, 'CLI list missing runs')
            pair = {'left_run_id': cli['run_id'], 'right_run_id': api['run_id']}
            comparison = request(base, '/api/v1/compare', pair)['comparison']
            check_comparison(comparison, 0.0)
            check_comparison(command('--root', runs, 'compare', cli['run_id'], api['run_id']), 0.0)
            changed = json.loads(json.dumps(study))
            changed['domain']['terrain']['elevation_m'] += 4.0
            _, negative = terminal(base, changed)
            require(negative['resolved_study_sha256'] != cli['resolved_study_sha256'], 'negative study hash')
            negative_fields = verify_archive(runs, negative)
            require(negative_fields != fields, 'negative fields unchanged')
            negative_comparison = request(base, '/api/v1/compare', {
                'left_run_id': cli['run_id'], 'right_run_id': negative['run_id']})['comparison']
            check_comparison(negative_comparison, 1.0)
            try:
                check_comparison(negative_comparison, 0.0)
            except AssertionError as error:
                wrong_comparison = str(error)
            else:
                raise AssertionError('deliberately wrong comparison unexpectedly passed')
            copy = tmp / 'copy'
            shutil.copytree(runs / cli['run_id'], copy)
        finally:
            server.terminate()
            try:
                server.wait(timeout=5)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
        source.unlink()
        shutil.rmtree(runs)
        require(not source.exists() and not runs.exists(), 'originals still exist')
        replay_root = tmp / 'replay'
        replay = command('--root', replay_root, 'run', copy / 'study.resolved.json')
        replay_fields = verify_archive(replay_root, replay)
        require(fields == replay_fields, 'independent replay fields differ')
        require(equivalent(cli, replay), 'replay manifest differs beyond ID and timestamps')
        print('# CLI and API parity and independent replay\n')
        print(f'- UTC: {datetime.datetime.now(datetime.timezone.utc).isoformat()}')
        print(f'- Machine: {platform.platform()}, Python {platform.python_version()}')
        print(f'- CLI SHA-256: `{digest(CLI)}`')
        print(f'- Server SHA-256: `{digest(SERVER)}`')
        print(f'- Runner SHA-256: `{digest(BIN / "hydroflow-runner")}`')
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
        toolchain = subprocess.check_output(['rustc', '--version'], cwd=ROOT, text=True).strip()
        print(f'- Source commit: `{commit}`')
        print(f'- Toolchain: `{toolchain}`')
        print(f'- Engine provenance: `{json.dumps(cli["engine"], sort_keys=True)}`')
        print(f'- Recorded CPU threads: {cli["resources"]["cpu_threads"]}')
        print(f'- Resolved study SHA-256: `{cli["resolved_study_sha256"]}`')
        print(f'- Negative study SHA-256: `{negative["resolved_study_sha256"]}`')
        print('- CLI/API manifests match except ID and timestamps; all inventory bytes verified.')
        print('- CLI and API comparisons returned zero; elevation +4 m produced differences of 1.0.')
        print(f'- Deliberately wrong zero comparison failed: `{wrong_comparison}`')
        print('- Copied archive replayed after removing original source and run root; field hashes match.')
        print(f'- Duration: {time.monotonic() - start:.3f} s')
        print('\n| Field path | Original SHA-256 | Changed SHA-256 |\n|---|---|---|')
        for path, value in sorted(fields.items()):
            print(f'| `{path}` | `{value}` | `{negative_fields[path]}` |')


if __name__ == '__main__':
    try:
        main()
    except Exception as exc:
        print(f'Parity FAILED: {type(exc).__name__}: {exc}', file=sys.stderr)
        sys.exit(1)
