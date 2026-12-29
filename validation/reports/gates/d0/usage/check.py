"""Verify clean reader trials from captured commands and artefacts."""
import hashlib
import json
import sys
from pathlib import Path
import subprocess

if not __debug__:
    sys.exit("Run the checks without Python optimisation")

root = Path('.work').resolve()
src = root / 'source'
sha = subprocess.check_output(['git', '-C', src, 'rev-parse', 'HEAD'], text=True).strip()
def h(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

assert h(Path('README.md')) == h(src/'README.md')
commands = Path('README.md').read_text().split('```sh\n')[1].split('```')[0]
study = json.loads((src/'crates/hydroflow-model/examples/dummy.json').read_text())
results = {'commit': sha, 'readme_sha256': h(src/'README.md'), 'packet_sha256': h(root/'reader.txt'),
           'commands': commands.splitlines(), 'installations': []}
for k in 'def':
    base = root/f'session-{k}'
    assert (base/'commands').read_text() == commands
    transcript = (base/'transcript').read_text()
    cid = (base/'cid').read_text().strip()
    assert len(cid) == 64 and int(cid, 16)
    assert (base/"image").read_text().strip() == (
        "sha256:5738ddb39d7f2420a5d43b86be907de09eed5c0751a034f233b3a0aa2d5cbebe"
    )
    assert 'Clean checkout, target and .work absent, empty build cache, offline sources' in transcript
    assert transcript.startswith(sha) and transcript.count('succeeded') == 3
    r = base/'results'
    m = json.loads((r/'3.out').read_text())
    assert m['state'] == 'completed' and m['engine']['commit'] == sha
    assert json.loads((r/"2.out").read_text()) == study
    d = r/'runs'/m['run_id']
    assert json.loads((d/'manifest.json').read_text()) == m
    assert h(d/'study.resolved.json') == m['resolved_study_sha256']
    assert json.loads((d/'study.resolved.json').read_text()) == study
    inventory = {a['path']: h(d/a['path']) for a in m['artefacts']}
    assert inventory and inventory == {a['path']: a['sha256'] for a in m['artefacts']}
    fields = {a['path']: a['sha256'] for a in m['artefacts'] if a['kind']=='field'}
    assert fields
    assert 'Finished' in (r/'1.err').read_text()
    results['installations'].append(dict(reader=k,
        container=cid, image=(base/'image').read_text().strip(), preflight=transcript.splitlines()[1],
        run_id=m['run_id'],state=m['state'],
        toolchain=m['engine']['toolchain'],exit_codes=[0,0,0],study=m['resolved_study_sha256'],
        verified_files=len(inventory),field_sha256=fields))
assert len({r['container'] for r in results['installations']}) == 3
assert len({r['run_id'] for r in results['installations']}) == 3
assert len({r['study'] for r in results['installations']}) == 1
assert all(r['field_sha256']==fields for r in results['installations'])
out = Path('validation/reports/gates/d0/usage')
out.mkdir(exist_ok=True, parents=True)
(out/'install.json').write_text(json.dumps(results,indent=2)+'\n')
print('All three clean installations and records verified.')
