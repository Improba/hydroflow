"""Build the isolated Rust packet experiment against the production D1 library."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / 'scripts/research/patch'
BUILD = ROOT / '.work/patch-build'
BASE = '30f88ed341c7870625ef5b0919f676fb93ad5819'
CONTROL = 'validation/reports/research/patch-controls.json'


def sha(path):
    with open(path, 'rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()


def verify():
    sources = json.loads((ROOT / CONTROL).read_bytes())['source_sha256']
    sources[CONTROL] = 'fa24ca4b6a5c924647a6bb3c72d3a415c293d280c5206e17f876e255b0f94c32'
    protocol = 'docs/science/patch-protocol.md'
    # At freeze the replay command and link to its output were appended to
    # the protocol after the six suites ran. Check the original bytes and
    # require the complete registered document to match the frozen commit.
    prefix = (ROOT / protocol).read_bytes().split(b'\nThe [preregistered checks]')[0]
    if hashlib.sha256(prefix).hexdigest() != sources.pop(protocol):
        raise ValueError('Changed preregistered protocol')
    for path, digest in sources.items():
        if sha(ROOT / path) != digest:
            raise ValueError(f'Changed preregistration artifact: {path}')
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', 'Cargo.toml', 'Cargo.lock',
                    protocol, 'rust-toolchain.toml', 'crates/hydroflow-engine', 'crates/hydroflow-model'],
                   check=True, cwd=ROOT)


def build(test=False):
    verify()
    BUILD.mkdir(parents=True, exist_ok=True)
    target = ROOT / '.work/d1-target'
    args = ['cargo', 'build', '--locked', '--offline', '--profile', 'ci', '--message-format=json',
            '-j1', '--target-dir', str(target), '-p', 'hydroflow-engine']
    artifacts = {}
    for raw in subprocess.check_output(args, cwd=ROOT).splitlines():
        item = json.loads(raw)
        if item['reason'] != 'compiler-artifact':
            continue
        name = item['target']['name']
        if name in ('hydroflow_model', 'hydroflow_engine'):
            library, = [file for file in item['filenames'] if file.endswith('.rlib')]
            if name in artifacts:
                raise ValueError(f'Duplicate artifact for {name}')
            artifacts[name] = library
    exe = BUILD / ('patch_tests' if test else 'packet')
    compiler = ['rustc', '--edition', '2024', '-O', '-Dwarnings', str(SRC / 'main.rs'),
                '-L', f'dependency={target}/ci/deps', '-o', str(exe)]
    for name in ['hydroflow_engine', 'hydroflow_model']:
        compiler.extend(['--extern', f'{name}={artifacts[name]}'])
    if test:
        compiler.append('--test')
    subprocess.run(compiler, cwd=ROOT, check=True)
    if test:
        subprocess.run([exe, '--test-threads=1'], cwd=ROOT, check=True)
    return exe


if __name__ == '__main__':
    if sys.argv[1:] not in ([], ['--test']):
        raise SystemExit('Use --test or no arguments')
    binary = build(test=len(sys.argv) > 1)
    print(binary.name, sha(binary))
