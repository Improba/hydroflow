#!/usr/bin/env python3
"""Verify one local campaign through CLI, HTTP and MCP and print Markdown evidence."""
from datetime import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import tomllib
from urllib.error import HTTPError

from parity import BIN, CLI, EXAMPLES, MCP, ROOT, McpClient, canonical, command, digest
from parity import http_server, request, require, service, verify_archive


LOT = 'campaign-api'
A03 = ROOT / 'validation/cases/a03-conservation-volume/case.toml'
CAMPAIGNS = '/api/v1/campaigns'


def fixture(bundle):
    """Translate the frozen formula using the short C1 campaign settings."""
    setup = tomllib.loads(A03.read_text(encoding='utf-8'))['setup']
    study = json.loads((EXAMPLES / 'hydraulic.json').read_bytes())
    columns, rows, spacing = setup['cells_x'], setup['cells_y'], setup['cell_size_m']
    elevation, depth = [], []
    for row in reversed(range(rows)):
        y = (row + 0.5) * spacing
        for column in range(columns):
            x = (column + 0.5) * spacing
            if 44 <= x < 50 and 10 <= y < 16:
                bed = 2.5
            else:
                radius = math.hypot(x - 20, y - 40)
                bed = (0.5 * math.sin(math.tau * x / 64) * math.cos(math.tau * y / 32)
                       + 0.3 * (x > 40) + max(0, 3 * (1 - radius / 12)))
            elevation.append(bed)
            wet = (x - 32)**2 + (y - 20)**2 < 100
            depth.append(max(0.0, setup['initial_surface_m'] - bed) if wet else 0.0)
    study['name'] = 'A03-derived campaign fixture'
    study['domain']['grid'].update(columns=columns, rows=rows, cell_width_m=spacing, cell_height_m=spacing)
    study['domain']['terrain']['elevation_m'] = elevation
    zeros = [0.0] * (columns * rows)
    study['conditions']['initial'] = {'depth_m': depth, 'qx_m2_s': zeros, 'qy_m2_s': zeros}
    study['conditions']['duration_s'] = 4
    for boundary in study['conditions']['boundaries']:
        boundary['end_index_exclusive'] = columns if boundary['edge'] in ('north', 'south') else rows
    study['outputs']['every_steps'] = 2
    study['numerics'].update(cfl=setup['cfl'], dry_depth=setup['dry_depth_threshold_m'], threads=2)

    (bundle / 'studies').mkdir(parents=True)
    entries, studies = [], {}
    for entry, roughness in [('baseline', setup['manning_n']), ('rougher', 0.04)]:
        study['numerics']['manning'] = {
            'default': {'n': roughness, 'source': 'Uniform synthetic A03 campaign roughness'},
            'zones': [], 'zone_ids': [],
        }
        name = f'studies/{entry}.json'
        studies[name] = canonical(study).decode() + '\n'
        (bundle / name).write_text(studies[name], encoding='utf-8')
        entries.append({'id': entry, 'study': name})
    campaign = canonical({'schema_version': 1, 'max_parallel': 1, 'runs': entries}).decode() + '\n'
    (bundle / 'campaign.json').write_text(campaign, encoding='utf-8')
    return {'campaign': campaign, 'studies': studies}, entries


def control(request_body, entries, bundle):
    """Leave the first entry valid and break the second study at preflight."""
    broken = dict(request_body['studies'])
    first, second = [entry['study'] for entry in entries]
    broken[second] = '{"schema_version":'
    (bundle / second).parent.mkdir(parents=True)
    for path in (first, second):
        (bundle / path).write_text(broken[path], encoding='utf-8')
    (bundle / 'campaign.json').write_text(request_body['campaign'], encoding='utf-8')
    return {**request_body, 'studies': broken}


def root_entries(root):
    # Planning adds to the local activity journal, which holds no run or campaign state.
    paths = (path.relative_to(root) for path in root.rglob('*'))
    return sorted(str(path) for path in paths if path.parts[0] != '.study-activity')


def reject_cli(root, path):
    rejected = subprocess.run([CLI, '--root', root, 'campaign', 'run', path], capture_output=True, timeout=30)
    require(rejected.returncode == 3 and not rejected.stdout and rejected.stderr,
            f'CLI malformed study returned {rejected.returncode}: {rejected.stderr!r}')
    require(not root.exists(), 'CLI malformed study created a run root')


def reject_http(base, malformed):
    try:
        request(base, CAMPAIGNS, malformed)
    except HTTPError as error:
        with error:
            require(error.code == 400 and json.load(error)['message'], 'HTTP malformed study diagnostic')
    else:
        raise AssertionError('HTTP accepted a malformed study')


def reject_mcp(mcp, malformed):
    rejected = mcp.raw_call('plan', {'tool': 'campaign_launch', 'arguments': malformed})
    require(rejected.get('isError') is True and any(item.get('text') for item in rejected['content']),
            f'MCP malformed study diagnostic: {rejected}')


def wait_report(lookup, launched):
    campaign_id = launched['campaign_id']
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        report = lookup(campaign_id)
        require(report['campaign_id'] == campaign_id, 'result returned a different campaign ID')
        if all(row['state'] not in ('queued', 'running') for row in report['runs']):
            return report
        require(sum(row['state'] == 'running' for row in report['runs']) <= 1, 'campaign exceeded its cap')
        time.sleep(0.05)
    raise AssertionError(f'campaign {campaign_id} timed out')


def verify_report(protocol, root, report, request_body, entries):
    require(report['schema_version'] == report['max_parallel'] == 1, f'{protocol}: campaign version or cap')
    require([(r['id'], r['study']) for r in report['runs']] == [(e['id'], e['study']) for e in entries],
            f'{protocol}: campaign entries differ')
    snapshot = root / '.campaigns' / report['campaign_id']
    require([path for path in snapshot.parent.iterdir() if path.is_dir()] == [snapshot],
            f'{protocol}: unexpected campaign records')
    require(json.loads((snapshot / 'result.json').read_bytes()) == report, f'{protocol}: result differs')
    require((snapshot / 'campaign.json').read_bytes() == request_body['campaign'].encode(),
            f'{protocol}: campaign snapshot bytes differ')
    finish_previous = None
    results = {}
    for row in report['runs']:
        context = f'{protocol}/{row["id"]}'
        require(row['state'] == 'completed' and row['error'] is None, f'{context}: {row}')
        run_id = row['run_id']
        require(run_id and row['archive'] == run_id, f'{context}: missing or wrong archive link')
        manifest = command('--root', root, 'inspect', run_id)
        require(manifest['run_id'] == run_id and manifest['state'] == 'completed'
                and manifest['model'] == 'swe_2d', f'{context}: wrong archive')
        fields = verify_archive(root, manifest)
        resolved_hash = manifest['resolved_study_sha256']
        saved_study = snapshot / 'studies' / row['id']
        source = request_body['studies'][row['study']].encode()
        require((saved_study / 'source.json').read_bytes() == source, f'{context}: study source bytes differ')
        require(digest(saved_study / 'study.resolved.json') == resolved_hash, f'{context}: wrong study hash')
        timestamps = manifest['timestamps']
        start = datetime.fromisoformat(timestamps['started_at'])
        finish = datetime.fromisoformat(timestamps['finished_at'])
        duration = (finish - start).total_seconds()
        threads = manifest['resources']['cpu_threads']
        require(threads == json.loads(source)['numerics']['threads'], f'{context}: wrong thread allocation')
        require(duration >= 0 and math.isclose(row['wall_time_s'], duration, rel_tol=0, abs_tol=1e-12),
                f'{context}: runtime differs from manifest')
        require(math.isclose(row['compute_cost_thread_s'], duration * threads, rel_tol=0, abs_tol=1e-12),
                f'{context}: compute cost differs from manifest')
        if finish_previous is not None:
            require(start >= finish_previous, f'{context}: cap or order violated')
        finish_previous = finish
        results[row['id']] = (resolved_hash, fields)
    archives = command('--root', root, 'list')
    require(sorted(run['run_id'] for run in archives) == sorted(row['run_id'] for row in report['runs']),
            f'{protocol}: unexpected runs in root')
    return results


def run(tmp):
    bundle = tmp / 'bundle'
    bad_bundle = tmp / 'malformed'
    request_body, entries = fixture(bundle)
    malformed = control(request_body, entries, bad_bundle)
    cli_root, http_root, mcp_root = (tmp / name for name in ('cli', 'http', 'mcp'))
    reject_cli(cli_root, bad_bundle / 'campaign.json')
    with (
        http_server(http_root, lot=LOT) as base,
        service(MCP, mcp_root, stdin=subprocess.PIPE, lot=LOT) as host,
    ):
        mcp = McpClient(host)
        tools = {tool['name'] for tool in mcp.rpc('tools/list', {})['tools']}
        require({'campaign_launch', 'campaign_result'} <= tools, 'campaign tools missing from discovery')
        before_http, before_mcp = root_entries(http_root), root_entries(mcp_root)
        reject_http(base, malformed)
        reject_mcp(mcp, malformed)
        require(root_entries(http_root) == before_http, 'HTTP malformed study left run or campaign state')
        require(root_entries(mcp_root) == before_mcp, 'MCP malformed study left run or campaign state')

        cli = command('--root', cli_root, 'campaign', 'run', bundle / 'campaign.json')
        http = wait_report(lambda cid: request(base, f'{CAMPAIGNS}/{cid}'),
                           request(base, CAMPAIGNS, request_body, status=202))
        plan = mcp.plan('campaign_launch', request_body)
        require(root_entries(mcp_root) == before_mcp, 'MCP campaign planning left run or campaign state')
        mcp_report = wait_report(lambda cid: mcp.call('campaign_result', {'campaign_id': cid}),
                                 mcp.execute('campaign_launch', request_body, plan))

    surfaces = [('CLI', cli_root, cli), ('HTTP', http_root, http), ('MCP', mcp_root, mcp_report)]
    results = [verify_report(protocol, root, report, request_body, entries)
               for protocol, root, report in surfaces]
    for entry in entries:
        key = entry['id']
        require(results[0][key] == results[1][key] == results[2][key], f'{key}: study or field hashes differ')
    base_study, base_fields = results[0]['baseline']
    rough_study, rough_fields = results[0]['rougher']
    require(base_study != rough_study and base_fields != rough_fields, 'roughness change had no effect')
    ids = {row['run_id'] for _, _, report in surfaces for row in report['runs']}
    require(len(ids) == 6, 'campaigns reused a run ID')
    return request_body, [(protocol, report) for protocol, _, report in surfaces], results[0]


def main():
    os.environ['HYDROFLOW_LOT'] = LOT
    work = ROOT / '.work'
    work.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=f'{LOT}-parity-', dir=work) as tmp:
        request_body, reports, results = run(Path(tmp))

    print('## Campaign parity\n')
    print('- The offline A03-derived case uses a 64 by 64 grid and a four-second release.')
    print('- Manning coefficients are 0.03 and 0.04. Runs use two threads with a concurrency cap of one.')
    print('- All three surfaces rejected the malformed second study before any run or snapshot appeared.')
    print('- All six archives verified. Ordered results, resolved study and field hashes agree by entry.')
    print('- Wall time and allocated thread-seconds match each run manifest. Run intervals respect the cap.')
    print(f'- Frozen A03 case SHA-256 `{digest(A03)}`.')
    print(f'- Campaign JSON SHA-256 `{hashlib.sha256(request_body["campaign"].encode()).hexdigest()}`.')
    print(f'- Worker binary SHA-256 `{digest(BIN / "hydroflow-runner")}`.')
    print('\n| Entry | Source study SHA-256 | Resolved study SHA-256 | Field inventory SHA-256 |'
          '\n|---|---|---|---|')
    for entry, (study_hash, fields) in results.items():
        source = request_body['studies'][f'studies/{entry}.json'].encode()
        source_hash = hashlib.sha256(source).hexdigest()
        field_hash = hashlib.sha256(canonical(fields)).hexdigest()
        print(f'| {entry} | `{source_hash}` | `{study_hash}` | `{field_hash}` |')
    print('\n| Surface | Entry | Run archive | Wall time (s) | Compute cost (thread-s) |'
          '\n|---|---|---|---:|---:|')
    for protocol, report in reports:
        for row in report['runs']:
            print(f'| {protocol} | {row["id"]} | `{row["archive"]}` | '
                  f'{row["wall_time_s"]:.3f} | {row["compute_cost_thread_s"]:.3f} |')


if __name__ == '__main__':
    try:
        main()
    except Exception as exc:
        print(f'Campaign parity FAILED: {type(exc).__name__}: {exc}', file=sys.stderr)
        sys.exit(1)
