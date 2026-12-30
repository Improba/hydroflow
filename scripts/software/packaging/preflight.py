#!/usr/bin/env python3
"""Exercise the staged headless payload and write a machine-readable verdict."""
import argparse
import hashlib
import http.client
import json
import os
import re
import select
import signal
import socket
import subprocess
import time
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[3]
EXAMPLES = SOURCE / 'crates/hydroflow-model/examples'
RUNS = '/api/v1/runs'
WAIT = 10


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def request(port, method, path, status, *, data=None, headers=None):
    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=WAIT)
    try:
        body = json.dumps(data) if data is not None else None
        headers = dict(headers or {})
        if body is not None:
            headers['Content-Type'] = 'application/json'
        connection.request(method, path, body=body, headers=headers)
        reply = connection.getresponse()
        payload = reply.read()
        require(reply.status == status,
                f'{method} {path}: expected {status}, got {reply.status}: {payload!r}')
        if reply.getheader('Content-Type', '').startswith('application/json'):
            return json.loads(payload)
        return None
    finally:
        connection.close()


def await_value(action, description):
    deadline = time.monotonic() + WAIT
    while time.monotonic() < deadline:
        value = action()
        if value is not None:
            return value
        time.sleep(0.02)
    raise RuntimeError(f'timed out waiting for {description}')


def terminal(port, run, state):
    def manifest_when_done():
        manifest = request(port, 'GET', f'{RUNS}/{run}', 200)['manifest']
        if manifest['state'] in {'queued', 'running'}:
            return None
        require(manifest['state'] == state, f'{run}: expected {state}, got {manifest["state"]}')
        require(manifest['run_id'] == run, 'inspection returned a different run')
        return manifest

    return await_value(manifest_when_done, f'{run} to reach {state}')


def proc_identity(pid):
    fields = Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()
    return int(fields[1]), fields[19]


def track_worker(root, run, server_pid, expected, markers):
    pid_file = root / '.active' / run / 'pid'

    def open_worker():
        try:
            pid = int(pid_file.read_text())
            handle = os.pidfd_open(pid)
        except (FileNotFoundError, ProcessLookupError, ValueError):
            return None
        try:
            parent, start_time = proc_identity(pid)
            require(parent == server_pid, f'worker {pid} is not a child of the trial service')
            actual = Path(os.readlink(f'/proc/{pid}/exe'))
            require(actual == expected, f'worker resolved to {actual}, expected {expected}')
            (markers / str(pid)).write_text(start_time + '\n')
            return pid, handle
        except BaseException:
            os.close(handle)
            raise

    return await_value(open_worker, 'live worker')


def wait_pidfd(handle):
    ready, _, _ = select.select([handle], [], [], WAIT)
    return bool(ready)


def direct_workers(server_pid, expected):
    for proc in Path('/proc').iterdir():
        if not proc.name.isdecimal():
            continue
        pid = int(proc.name)
        handle = None
        try:
            # Pin the process before trusting its parent and executable.
            handle = os.pidfd_open(pid)
            parent, _ = proc_identity(pid)
            if parent != server_pid or Path(os.readlink(proc / 'exe')) != expected:
                continue
            owned, handle = handle, None
            yield owned
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        finally:
            if handle is not None:
                os.close(handle)


def cleanup(child, worker, pid_handle, phase):
    # The worker may have its own process group. Check owned direct children
    # while the original server is alive, then use pidfds to avoid PID reuse.
    handles = list(direct_workers(child.pid, worker)) if child.poll() is None else []
    if pid_handle is not None:
        handles.append(pid_handle)
    survivors = [handle for handle in handles if not select.select([handle], [], [], 0)[0]]
    phase['forced_worker_cleanup'] = bool(survivors)
    try:
        for handle in survivors:
            try:
                signal.pidfd_send_signal(handle, signal.SIGKILL)
            except ProcessLookupError:
                pass
        for handle in handles:
            require(wait_pidfd(handle), 'trial worker survived cleanup')
    finally:
        for handle in handles:
            os.close(handle)
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=WAIT)
            except subprocess.TimeoutExpired:
                phase['forced_server_cleanup'] = True
                child.kill()
                child.wait(timeout=WAIT)
        phase['server_exit_status'] = child.returncode


def listeners(pid):
    output = subprocess.check_output(['ss', '-H', '-lntup'], text=True, timeout=WAIT)
    return [line for line in output.splitlines() if f'pid={pid},' in line]


def archive_digests(root, manifest):
    archive = root / manifest['run_id']
    stored = json.loads((archive / 'manifest.json').read_text())
    require(stored == manifest, 'terminal manifest differs from the archive')
    study = digest(archive / 'study.resolved.json')
    require(study == manifest['resolved_study_sha256'], 'resolved study digest differs')
    fields = {}
    for entry in manifest['artefacts']:
        item = archive / entry['path']
        require(item.stat().st_size == entry['size_bytes'], f'wrong size for {entry["path"]}')
        actual = digest(item)
        require(actual == entry['sha256'], f'wrong digest for {entry["path"]}')
        if entry['kind'] == 'field':
            fields[entry['path']] = actual
    require(fields, 'archive contains no field files')
    return {'study.resolved.json': study, 'fields': fields}


def check_requests(port, http_root, cli_root, cli_manifest, results):
    list_path = f'{RUNS}/list'
    origin = f'http://127.0.0.1:{port}'
    require(request(port, 'POST', list_path, 200, data={}, headers={'Origin': origin})['runs'] == [],
            'fresh service root contains runs')
    for header, value in [('Host', 'example.invalid'), ('Origin', 'https://example.invalid')]:
        request(port, 'POST', list_path, 403, data={}, headers={header: value})
    results['host_and_origin'] = 'passed'

    request(port, 'GET', f'{RUNS}/%2E%2E%2Foutside', 400)
    run = cli_manifest['run_id']
    request(port, 'GET', f'{RUNS}/{run}', 404)
    archive = cli_root / run
    before = archive_digests(cli_root, cli_manifest)
    link = http_root / run
    try:
        link.symlink_to(archive, target_is_directory=True)
        request(port, 'GET', f'{RUNS}/{run}', 409)
    finally:
        link.unlink(missing_ok=True)
    require(before == archive_digests(cli_root, cli_manifest), 'outside-root archive changed')
    results['path_and_root_isolation'] = 'passed'


def run_trial(work, results):
    stage = work / 'HydroFlow.AppDir'
    binary = stage / 'usr/bin'
    with (work / 'payload.sha256').open() as manifest:
        subprocess.run(['sha256sum', '-c', '-'], stdin=manifest, cwd=stage, check=True, timeout=WAIT)

    scratch = work / 'preflight'
    scratch.mkdir(mode=0o700)
    home, markers, http_root, cli_root = [scratch / name for name in ('home', 'pids', 'http', 'cli')]
    home.mkdir()
    markers.mkdir()
    env = {'PATH': os.defpath, 'HOME': str(home), 'LC_ALL': 'C', 'TZ': 'UTC',
           'HYDROFLOW_LOT': 'package-probe'}
    study_file = EXAMPLES / 'hydraulic.json'
    study = json.loads(study_file.read_text())
    cli_manifest = json.loads(subprocess.check_output(
        [binary / 'hydroflow', '--root', cli_root, 'run', study_file],
        cwd=home, env=env, timeout=WAIT,
    ))
    results['fixture_sha256'] = digest(study_file)

    expected_worker = binary / 'hydroflow-runner'
    pid_handle = None
    with (scratch / 'service.stderr').open('w') as log:
        with subprocess.Popen([stage / 'AppRun', '--root', http_root, '--port', '0'],
                              cwd=home, env=env, stdout=subprocess.PIPE,
                              stderr=log, text=True, start_new_session=True) as child:
            try:
                (markers / str(child.pid)).write_text(proc_identity(child.pid)[1] + '\n')
                ready, _, _ = select.select([child.stdout], [], [], WAIT)
                require(ready, 'service did not report readiness')
                address = child.stdout.readline().strip()
                (scratch / 'service.stdout').write_text(address + '\n')
                match = re.fullmatch(r'http://127\.0\.0\.1:(\d{1,5})', address)
                require(match, f'expected a loopback URL, received {address!r}')
                port = int(match[1])
                actual = listeners(child.pid)
                require(len(actual) == 1 and actual[0].split()[4] == f'127.0.0.1:{port}',
                        f'unexpected listeners: {actual}')
                results['listener'] = actual[0]

                check_requests(port, http_root, cli_root, cli_manifest, results)
                run = request(port, 'POST', RUNS, 202, data=study)['run_id']
                http_digest = archive_digests(http_root, terminal(port, run, 'completed'))
                require(http_digest == archive_digests(cli_root, cli_manifest),
                        'HTTP/CLI study or fields differ')
                results['http_and_cli_archive'] = http_digest

                # Use the long dummy fixture from the existing HTTP cancellation control.
                long_run = json.loads((EXAMPLES / 'dummy.json').read_text())
                long_run['conditions']['duration_s'] = 100_000
                long_run['outputs']['every_steps'] = 1000
                run = request(port, 'POST', RUNS, 202, data=long_run)['run_id']
                worker_pid, pid_handle = track_worker(http_root, run, child.pid, expected_worker, markers)
                results['worker'] = {'pid': worker_pid, 'path': str(expected_worker.relative_to(stage))}
                ack = request(port, 'POST', f'{RUNS}/{run}/cancel', 202)
                require(ack['cancellation_requested'] is True, 'service did not acknowledge cancellation')
                terminal(port, run, 'cancelled')
                require(wait_pidfd(pid_handle), 'cancelled worker still running')
                results['worker']['exit'] = 'observed via pidfd after cancellation'
            finally:
                cleanup(child, expected_worker, pid_handle, results)

    require(not results['forced_worker_cleanup'], 'trial worker needed forced cleanup')
    require(not results.get('forced_server_cleanup'), 'service needed forced cleanup')
    require(results['server_exit_status'] in (0, -signal.SIGTERM), 'unexpected service exit status')
    with socket.socket() as probe:
        probe.settimeout(1)
        require(probe.connect_ex(('127.0.0.1', port)) != 0, 'listener remains reachable after exit')
    results['listener_closed'] = True


def stop_preflight(_number, _frame):
    raise RuntimeError('preflight termination requested')


def main():
    signal.signal(signal.SIGTERM, stop_preflight)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('work', type=Path)
    work = parser.parse_args().work.resolve(strict=True)
    report = work / 'preflight.json'
    with report.open('x') as stream:
        results = {}
        try:
            run_trial(work, results)
            results['status'] = 'passed'
        except Exception as error:
            results.update(status='failed', error=str(error))
            raise
        finally:
            json.dump(results, stream, indent=2, sort_keys=True)
            stream.write('\n')
    print(report)


if __name__ == '__main__':
    main()
