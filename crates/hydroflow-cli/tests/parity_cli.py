"""CLI process control for the cross-interface parity check."""
import json
import subprocess


def command(executable, *args):
    result = subprocess.run([str(executable), *map(str, args)], capture_output=True, text=True, timeout=30)
    if result.returncode:
        raise AssertionError(f'CLI {args}: {result.returncode} {result.stderr}')
    return json.loads(result.stdout)
