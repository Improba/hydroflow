"""Reconcile the archived C1 reports without running the scheduler again."""
import hashlib
import json
import subprocess
from decimal import Decimal
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tracked_digest(commit, path):
    raw = subprocess.check_output(['git', 'show', commit + ':' + path], cwd=ROOT)
    return hashlib.sha256(raw).hexdigest()


def read(path):
    return json.loads((HERE / path).read_bytes())


def check_runs(text):
    rows = [line.split('|') for line in text.splitlines() if line.startswith(
        ('| CLI | baseline |', '| HTTP | baseline |', '| MCP | baseline |',
         '| CLI | rougher |', '| HTTP | rougher |', '| MCP | rougher |'))]
    pairs = {(row[1].strip(), row[2].strip()) for row in rows}
    assert pairs == {(s, e) for s in ('CLI', 'HTTP', 'MCP') for e in ('baseline', 'rougher')}
    assert len(rows) == len({row[3] for row in rows}) == 6
    for row in rows:
        assert Decimal(row[4]) > 0 and Decimal(row[4]) * 2 == Decimal(row[5])
    assert 'All six archives verified' in text


def check_scheduler(report):
    workflow = report['workflow']
    assert report['passed'] and report['mode'] == 'workflow'
    assert report['build']['static_elf_verified']
    assert workflow['cap_verified'] and workflow['task_count'] == 2
    tasks = workflow['tasks']
    assert len(tasks) == 2 and {t['id'] for t in tasks} == {'base', 'rougher'}
    for task in tasks:
        assert task['state'] == 'COMPLETED' and task['collection'] == 'verified'
        assert task['archive_inventory_verified'] and len(task['field_inventory']) == 13
    cancelled = workflow['cancelled']['collection']['tasks']
    assert len(cancelled) == 2 and all(t['state'] == 'CANCELLED' for t in cancelled)
    controls = workflow['controls']
    changed = controls['changed_input']
    assert changed['rejected'] and changed['scheduler_unchanged'] and changed['exit_code']
    for name, result in [('missing_output', 'missing'), ('changed_archive', 'invalid')]:
        assert [t['collection'] for t in controls[name]['tasks']] == [result, 'verified']
    replay = workflow['replay']
    assert replay['field_count'] == 13 and replay['field_hashes_match']
    assert replay['source_archive_inventory_verified'] and replay['replay_archive_inventory_verified']
    assert replay['source_run_id'] in {t['run_id'] for t in tasks}


def main():
    if not __debug__:
        raise SystemExit('Run without Python optimisation')
    commit = (HERE / 'revision.txt').read_text().strip()
    standard = read('standard.json')
    report = read('slurm.json')
    text = (HERE / 'software.log').read_text()
    assert commit == standard['commit'] == report['commit'] and commit in text
    assert not standard['worktree_dirty'] and standard['xtask_build_inputs_verified']
    assert standard['scientific_evidence'] and standard['profile'] == 'standard'
    ready = [c for c in standard['cases'] if c['status'] == 'ready']
    assert len(ready) == 29 and all(c['verdict'] == 'pass' for c in ready)
    assert report['build']['lock_sha256'] == tracked_digest(commit, 'Cargo.lock')
    assert standard['lock_sha256'] == tracked_digest(commit, 'validation/cases.lock')
    previous = read('../../d1/evidence/standard.json')
    for key in ('engine_sha256', 'lock_sha256'):
        assert previous[key] == standard[key]
    for key in ('id', 'verdict', 'metrics', 'thresholds'):
        assert [c[key] for c in previous['cases']] == [c[key] for c in standard['cases']]
    assert read('pairs.json') == read('../../d1/evidence/pairs.json')
    assert digest(HERE / 'slurm.json') in text and report['image']['id'] in text
    assert 'rejects_bundles_then_validates_campaign_archives_and_replays_a_copy ... ok' in (
        HERE / 'checks.log').read_text()
    check_runs(text)
    check_scheduler(report)
    for folder in ('initial', 'readers', 'blind', 'verified'):
        installs = read(folder + '/install.json')
        assert installs['readme_sha256'] == tracked_digest(installs['commit'], 'README.md')
        folder_path = HERE / folder
        assert installs['packet_sha256'] == digest(folder_path / 'packet.txt')
        if folder in ('blind', 'verified'):
            sessions = read(folder + '/sessions.json')
            assert [s['model'] for s in sessions] == ['gpt-6.2-sol', 'gpt-6.1-terra', 'gpt-6-luna']
            for slot in 'def':
                assert (folder_path / (slot + '.probe')).read_text().strip() == '391 INACCESSIBLE'
        group = installs['installations']
        assert len(group) == len({row['container'] for row in group}) == 3
        assert all(row['state'] == 'completed' and row['verified_files'] == 16 for row in group)
    print('C1 recorded evidence checks passed at ' + commit)


if __name__ == '__main__':
    main()
