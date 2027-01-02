#!/usr/bin/env python3
"""Exercise CLI, HTTP and MCP parity and replay from a copied archive."""
from contextlib import contextmanager
import datetime
import gzip
import hashlib
import importlib.util
import json
import os
import platform
import queue
import select
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path
from terrain_parity import require, verify_terrain

ROOT = Path(__file__).resolve().parents[3]
BIN = (ROOT / sys.argv[1]).resolve()
CLI = BIN / 'hydroflow'
helper = ROOT / 'crates/hydroflow-cli/tests/parity_cli.py'
spec = importlib.util.spec_from_file_location('cli_controls', helper)
cli_controls = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cli_controls)
SERVER = BIN / 'hydroflow-server'
MCP = BIN / 'hydroflow-mcp'
EXAMPLES = ROOT / 'crates/hydroflow-model/examples'
THREADS = (1, 2, 8)
PUBLIC_DOCUMENTS = {
    'sheet': ('docs/science/models/shallow-water-2d.md', 'text/markdown'),
    'limits': ('docs/science/limits.md', 'text/markdown'),
    'matrix': ('docs/science/validation.md', 'text/markdown'),
    'report': ('validation/reports/gates/d1/evidence/etendu.json', 'application/json'),
}
MCP_RESULT_LIMIT = 128 * 1024


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(*args):
    return cli_controls.command(CLI, *args)


def canonical(value):
    return json.dumps(value, allow_nan=False, sort_keys=True, separators=(',', ':')).encode()


def request(base, path, body=None, *, binary=False, status=None):
    data = None if body is None else json.dumps(body).encode()
    headers = {} if data is None else {'Content-Type': 'application/json'}
    req = urllib.request.Request(base + path, data=data, headers=headers)
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    with opener.open(req, timeout=30) as r:
        if status is not None:
            require(r.status == status, f'HTTP {path} returned {r.status}, expected {status}')
        if binary:
            return r.read()
        response = json.load(r)
        if isinstance(response, dict):
            response.pop('codes', None)  # Only HTTP gives codes beside its sentences.
        return response


def wait_completed(inspect, run_id):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        manifest = inspect(run_id)['manifest']
        if manifest['state'] not in ('queued', 'running'):
            require(manifest['state'] == 'completed', f'run failed: {manifest}')
            require(manifest['run_id'] == run_id, f'inspection returned a different run for {run_id}')
            return manifest
        time.sleep(0.05)
    raise AssertionError(f'run {run_id} timed out')


def terminal(base, study):
    launch = request(base, '/api/v1/runs', study)
    return launch, wait_completed(lambda run_id: request(base, '/api/v1/runs/' + run_id), launch['run_id'])


@contextmanager
def service(executable, root, *args, lot='d1-8', **pipes):
    with subprocess.Popen([str(executable), '--root', str(root), *args], stdout=subprocess.PIPE,
                          text=True, encoding='utf-8', env={**os.environ, 'HYDROFLOW_LOT': lot},
                          **pipes) as child:
        try:
            yield child
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()


@contextmanager
def http_server(root, *, lot='d1-8'):
    with service(SERVER, root, '--port', '0', lot=lot) as server:
        ready, _, _ = select.select([server.stdout], [], [], 10)
        require(ready, 'server did not start')
        base = server.stdout.readline().strip()
        require(base.startswith('http://127.0.0.1:'), f'invalid server address: {base}')
        yield base


class McpClient:
    def __init__(self, process):
        self.process = process
        self.responses = queue.Queue()
        self.last_id = 0
        threading.Thread(target=self.read_responses, daemon=True).start()
        version = '2025-11-25'
        initialized = self.rpc('initialize', {
            'protocolVersion': version, 'capabilities': {},
            'clientInfo': {'name': 'hydroflow-parity', 'version': '1'},
        })
        require(initialized['protocolVersion'] == version, 'MCP protocol negotiation failed')
        self.send({'method': 'notifications/initialized'})

    def read_responses(self):
        for line in self.process.stdout:
            self.responses.put(line)
        self.responses.put('')

    def send(self, message):
        self.process.stdin.write(json.dumps({'jsonrpc': '2.0', **message}) + '\n')
        self.process.stdin.flush()

    def rpc(self, method, params):
        self.last_id += 1
        self.send({'id': self.last_id, 'method': method, 'params': params})
        try:
            line = self.responses.get(timeout=30)
        except queue.Empty as error:
            raise AssertionError(f'MCP {method} timed out') from error
        require(line, f'MCP exited while handling {method}')
        reply = json.loads(line)
        require(reply['jsonrpc'] == '2.0' and reply.get('id') == self.last_id,
                f'unexpected MCP response to {method}')
        require('error' not in reply, f'MCP {method} failed: {reply.get("error")}')
        result = reply['result']
        if method in ('tools/call', 'tools/list'):
            size = len(json.dumps(result, ensure_ascii=False, separators=(',', ':')).encode())
            require(size <= MCP_RESULT_LIMIT, f'MCP {method} returned {size} bytes')
        return result

    def raw_call(self, tool, args):
        return self.rpc('tools/call', {'name': tool, 'arguments': args})

    def call(self, tool, args):
        result = self.raw_call(tool, args)
        require(not result.get('isError'), f'MCP {tool} failed: {result.get("content")}')
        return result['structuredContent']

    def plan(self, tool, args, *, baseline=None):
        inputs = {'tool': tool, 'arguments': args}
        if baseline is not None:
            inputs['baseline'] = baseline
        plan = self.call('plan', inputs)
        require(plan['plan_id'] and plan['preview']['operation'] == tool, f'Invalid MCP plan for {tool}')
        return plan

    def execute(self, tool, args, plan):
        return self.call(tool, {'plan_id': plan['plan_id'], 'arguments': args})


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


def hydraulic_study():
    study = json.loads((EXAMPLES / 'hydraulic.json').read_bytes())
    study['name'] = 'Hydraulic interface parity: advancing wet front'
    # Nine blocks of 256 cells exercise the parallel reductions at every worker count.
    columns = rows = 48
    study['domain']['grid'].update(columns=columns, rows=rows)
    terrain = study['domain']['terrain']
    tile = terrain['elevation_m']
    terrain['elevation_m'] = [tile[(y % 2) * 3 + x % 3] for y in range(rows) for x in range(columns)]
    for boundary in study['conditions']['boundaries']:
        boundary['end_index_exclusive'] = columns if boundary['edge'] in ('north', 'south') else rows
    study['conditions']['initial'] = {
        'depth_m': [1.0 - z if i % columns < columns // 2 else 0.0
                    for i, z in enumerate(terrain['elevation_m'])],
        'qx_m2_s': [0.0] * (columns * rows),
        'qy_m2_s': [0.0] * (columns * rows),
    }
    study['numerics']['manning']['zone_ids'] = [0] * (columns * rows - 1) + [1]
    return study


def hydraulic_results(root, manifest, study, fetch_chunk=None):
    archive = root / manifest['run_id']
    hashes = verify_archive(root, manifest)
    grid = study['domain']['grid']
    rows, columns = grid['rows'], grid['columns']
    duration = study['conditions']['duration_s']
    frame_count = duration // study['outputs']['every_steps'] + 1
    fields = {'fields/zarr.json'}
    chunks = set()
    for field in study['outputs']['fields']:
        prefix = f'fields/{field["name"]}'
        metadata = f'{prefix}/zarr.json'
        array = json.loads((archive / metadata).read_bytes())
        require(array['shape'] == [frame_count, rows, columns] and array['data_type'] == 'float64',
                f'unexpected field shape or precision: {metadata}')
        fields.add(metadata)
        chunks.update(f'{prefix}/c/{i}/0/0' for i in range(frame_count))
    require(hashes.keys() == fields | chunks, 'hydraulic field inventory differs from the study')
    results = {path: (archive / path).read_bytes() for path in sorted(fields | chunks)}
    if fetch_chunk is not None:
        for path in sorted(chunks):
            require(fetch_chunk(hashes[path]) == results[path], f'HTTP field bytes differ: {path}')
    for path in ('series.csv', 'diagnostics/maxima.json'):
        require(any(item['path'] == path for item in manifest['artefacts']), f'missing inventory item {path}')
        results[path] = (archive / path).read_bytes()
    maxima = json.loads(results['diagnostics/maxima.json'])
    require((maxima['nx'], maxima['ny']) == (columns, rows), 'diagnostic maxima grid differs')
    require(max(maxima['max_froude']) > 0.0, 'diagnostic maxima do not show any moving water')
    summary = manifest['diagnostics']
    require(summary['elapsed_s'] == duration and summary['step_count'] > 1, 'hydraulic evolution missing')
    stored = json.loads((archive / 'manifest.json').read_bytes())
    results['manifest diagnostics'] = canonical(summary)
    require(results['manifest diagnostics'] == canonical(stored['diagnostics']), 'archive diagnostics differ')

    depth_format = f'<{rows * columns}d'
    initial = study['conditions']['initial']['depth_m']
    require(gzip.decompress(results['fields/depth/c/0/0/0']) == struct.pack(depth_format, *initial),
            'initial depth does not match the study')
    final = struct.unpack(depth_format, gzip.decompress(results[f'fields/depth/c/{frame_count - 1}/0/0']))
    dry_depth = study['numerics']['dry_depth']
    wet_cells = sum(before == 0.0 and after > dry_depth for before, after in zip(initial, final, strict=True))
    require(wet_cells > 0, 'no initially dry cell became wet')
    return results, wet_cells


def discovery(base, mcp):
    tools = {tool['name'] for tool in mcp.rpc('tools/list', {})['tools']}
    require({'validate', 'plan', 'launch', 'monitor', 'inspect', 'resume', 'models', 'document'} <= tools,
            'MCP tool discovery is incomplete')
    cli = command('models')
    require(cli == request(base, '/api/v1/models', {}) == mcp.call('models', {}), 'models differ by protocol')
    models = {item['model']: item for item in cli['models']}
    require(len(cli['models']) == 2 and models.keys() == {'dummy', 'swe_2d'}, 'unexpected models')
    require(all(item['label'].strip() for item in models.values()), 'empty model label')
    require(models['dummy']['documents'] == [] and models['swe_2d']['documents'] == list(PUBLIC_DOCUMENTS),
            'unexpected model documents')
    proof = []
    for document, (path, media_type) in PUBLIC_DOCUMENTS.items():
        source = (ROOT / path).read_bytes()
        metadata = {'document': document, 'source': path, 'media_type': media_type}
        sha256 = hashlib.sha256(source).hexdigest()
        expected = {**metadata, 'content': source.decode('utf-8')}
        args = {'document': document}
        outputs = {'CLI': command('document', document), 'HTTP': request(base, '/api/v1/document', args)}
        for protocol, output in outputs.items():
            require(output == expected, f'{protocol} {document} response differs from {path}')
        require(mcp.call('document', args) == {**metadata, 'sha256': sha256},
                f'MCP {document} reference differs from {path}')
        proof.append((document, path, len(source), sha256))
    return proof


def hydraulic_parity(tmp):
    study = hydraulic_study()
    source = tmp / 'hydraulic.json'
    cli_root = tmp / 'hydraulic-cli'
    http_root = tmp / 'hydraulic-http'
    mcp_root = tmp / 'hydraulic-mcp'
    run_ids = set()
    evidence = []
    reference = None
    reference_study = None
    with http_server(http_root) as base, service(MCP, mcp_root, stdin=subprocess.PIPE) as process:
        mcp = McpClient(process)
        proof = discovery(base, mcp)
        for threads in THREADS:
            study['numerics']['threads'] = threads
            source.write_bytes(canonical(study))
            require(command('validate', source) == study, f'CLI hydraulic validation differs at {threads}')
            cli = command('--root', cli_root, 'run', source)
            require(command('--root', cli_root, 'inspect', cli['run_id']) == cli,
                    'CLI hydraulic inspect differs')
            http_validated = request(base, '/api/v1/studies/validate', study)
            started_http, http = terminal(base, study)
            mcp_validated = mcp.call('validate', study)
            plan = mcp.plan('launch', study)
            estimate = request(base, '/api/v1/studies/estimate', study)
            require(plan['preview']['estimate'] == estimate, 'MCP planned estimate differs from HTTP')
            started_mcp = mcp.execute('launch', study, plan)
            mcp_run = wait_completed(lambda run_id: mcp.call('inspect', {'run_id': run_id}),
                                     started_mcp['run_id'])
            resolved_hash = cli['resolved_study_sha256']
            responses = (http_validated, started_http, mcp_validated, started_mcp)
            require(all(info['resolved_study_sha256'] == resolved_hash for info in responses),
                    f'launch or validation hash differs at {threads} threads')
            run_path = f'/api/v1/runs/{http["run_id"]}'

            def http_chunk(sha256):
                return request(base, f'{run_path}/fields/{sha256}', binary=True)

            variants = [('CLI', cli_root, cli, None), ('HTTP', http_root, http, http_chunk),
                        ('MCP', mcp_root, mcp_run, None)]
            for protocol, root, manifest, fetch_chunk in variants:
                run_id = manifest['run_id']
                context = f'{protocol} with {threads} threads ({run_id})'
                require(run_id not in run_ids, f'reused run: {context}')
                run_ids.add(run_id)
                require(manifest['model'] == 'swe_2d' and manifest['state'] == 'completed', context)
                require(manifest['resolved_study_sha256'] == resolved_hash, f'study hash differs: {context}')
                recorded = manifest['resources']['cpu_threads']
                require(recorded == threads == manifest['engine']['threads'],
                        f'wrong worker count: {context}')
                resolved = json.loads((root / run_id / 'study.resolved.json').read_bytes())
                require(resolved['numerics'].pop('threads') == threads,
                        f'wrong resolved worker count: {context}')
                if reference_study is None:
                    reference_study = canonical(resolved)
                require(canonical(resolved) == reference_study, f'resolved inputs differ: {context}')
                results, wet_cells = hydraulic_results(root, manifest, study, fetch_chunk)
                if reference is None:
                    reference = results
                require(results.keys() == reference.keys(), f'output inventory differs: {context}')
                for path, data in results.items():
                    require(data == reference[path], f'{path} bytes differ: {context}')
                evidence.append((protocol, recorded, run_id, resolved_hash))

    print('\n## Hydraulic parity\n')
    print(f'- MCP binary SHA-256: `{digest(MCP)}`')
    print('- The 48 × 48 study repeats the example bed and starts with its east half dry.')
    print(f'- At {study["conditions"]["duration_s"]} s, {wet_cells} initially dry cells are wet.')
    print('- Separate run roots and distinct run IDs for all nine executions.')
    print('- All runs match field, series and maxima bytes and canonical manifest diagnostics.')
    print('- HTTP field downloads match their archive chunks. Both manifest worker counts match the study.')
    print('\n| Protocol | CPU threads | Run ID | Resolved study SHA-256 |\n|---|---:|---|---|')
    for protocol, recorded, run_id, sha256 in evidence:
        print(f'| {protocol} | {recorded} | `{run_id}` | `{sha256}` |')
    print('\n| Verified output | SHA-256 |\n|---|---|')
    for path, data in reference.items():
        print(f'| `{path}` | `{hashlib.sha256(data).hexdigest()}` |')
    print('\n## Model and document discovery\n')
    print('- CLI, HTTP and MCP return the same dummy and 2D model entries and document lists.')
    print('- CLI and HTTP return the exact document bytes. MCP records their SHA-256 and metadata.')
    print('\n| Document | Source | Bytes | SHA-256 |\n|---|---|---:|---|')
    for document, path, size, sha256 in proof:
        print(f'| `{document}` | [{path}](../../{path}) | {size} | `{sha256}` |')


def main():
    start = time.monotonic()
    work = ROOT / '.work'
    work.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='parity-', dir=work) as tmp:
        tmp = Path(tmp)
        source = tmp / 'source.json'
        source.write_bytes((EXAMPLES / 'dummy.json').read_bytes())
        study = json.loads(source.read_text())
        runs = tmp / 'runs'
        validated_cli = command('validate', source)
        require(validated_cli == study, 'CLI validation differs')
        require(command('--root', runs, 'list') == [], 'initial list is not empty')
        cli = command('--root', runs, 'run', source)
        require(cli['state'] == 'completed', 'CLI run did not complete')
        require(command('--root', runs, 'inspect', cli['run_id']) == cli, 'CLI inspection differs')
        with http_server(runs) as base:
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
        source.unlink()
        shutil.rmtree(runs)
        require(not source.exists() and not runs.exists(), 'originals still exist')
        replay_root = tmp / 'replay'
        replay = command('--root', replay_root, 'run', copy / 'study.resolved.json')
        replay_fields = verify_archive(replay_root, replay)
        require(fields == replay_fields, 'independent replay fields differ')
        require(equivalent(cli, replay), 'replay manifest differs beyond ID and timestamps')
        print('# Software interface verification\n')
        print('## Synthetic CLI and API parity and independent replay\n')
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
        hydraulic_parity(tmp)
        terrain = tmp / 'terrain'
        terrain.mkdir()
        with (http_server(terrain / 'http') as base,
              service(MCP, terrain / 'mcp', stdin=subprocess.PIPE) as process):
            verify_terrain(terrain, command, lambda path, body: request(base, path, body), McpClient(process))


if __name__ == '__main__':
    try:
        main()
    except Exception as exc:
        print(f'Parity FAILED: {type(exc).__name__}: {exc}', file=sys.stderr)
        sys.exit(1)
