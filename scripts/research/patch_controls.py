#!/usr/bin/env python3
"""Replay and capture the independent preregistered checks for a U4 trial."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
MODULES = ['patch_reference', 'patch_scoring', 'patch_budget', 'patch_pressure', 'patch_sign', 'd1_oracle']
SOURCES = ['docs/science/patch-protocol.md', 'docs/science/patch-physics.md',
           'scripts/research/vertical_reference.py', 'scripts/research/d1_oracle.rs',
           'scripts/research/patch_controls.py', *(f'scripts/research/{m}.py' for m in MODULES)]
ENV = {'OPENBLAS_NUM_THREADS': '1', 'OMP_NUM_THREADS': '1', 'MKL_NUM_THREADS': '1'}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def sources():
    return {path: digest((ROOT / path).read_bytes()) for path in SOURCES}


def replay():
    import numpy
    import scipy

    report = {
        'scope': 'Independent reference and control checks only. No U4 candidate result.',
        'source_sha256': sources(), 'thread_limits': ENV, 'python': sys.version.split()[0],
        'numpy': numpy.__version__, 'scipy': scipy.__version__, 'checks': {},
    }
    for module in MODULES:
        command = ['python3', '-I', '-B', f'scripts/research/{module}.py']
        proc = subprocess.run([sys.executable, *command[1:]], cwd=ROOT, capture_output=True,
                              env={**os.environ, **ENV})
        check = {'command': command, 'exit': proc.returncode, 'stdout_sha256': digest(proc.stdout),
                 'stderr_sha256': digest(proc.stderr), 'passed': False}
        report['checks'][module] = check
        try:
            result = json.loads(proc.stdout)
        except (ValueError, UnicodeError):
            continue
        check['result'] = result
        verdict = 'accepted' if module == 'patch_reference' else 'passed'
        check['passed'] = proc.returncode == 0 and result.get(verdict) is True
    report['passed'] = sources() == report['source_sha256'] and all(
        item['passed'] for item in report['checks'].values())
    return report


if __name__ == '__main__':
    os.environ.update(ENV)
    record = replay()
    print(json.dumps(record, sort_keys=True, indent=2, allow_nan=False))
    raise SystemExit(0 if record['passed'] else 1)
