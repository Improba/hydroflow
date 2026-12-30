"""Prepare and capture the public terrain recovery exercise."""
import base64
import hashlib
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from terrain_raster import raster

SOURCE = 'Studio synthetic GeoTIFF'
LICENCE = 'Project test fixture'
DATE = '2026-01-01'
BED = 'Exercise terrain used as bed, with no supplied bathymetry.'
OPTIONS = {'source': SOURCE, 'licence': LICENCE, 'source_date': DATE}
LABELS = {f'{name}.tif | {SOURCE} | {LICENCE} | {DATE} | {BED}': f'{name}.tif'
          for name in ('First', 'Corrected')}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def request(base, path, value=None):
    data = None if value is None else json.dumps(value).encode()
    req = urllib.request.Request(base + '/api/v1/' + path, data,
                                 {'Content-Type': 'application/json'})
    with urllib.request.urlopen(req, timeout=30) as response:
        return json.load(response)


def upload(base, data):
    digest = sha(data)
    request(base, 'terrain/upload-chunk', {'input_sha256': digest, 'size_bytes': len(data),
            'offset_bytes': 0, 'data_base64': base64.b64encode(data).decode()})
    return request(base, 'terrain/import', {'input_sha256': digest, 'options': OPTIONS})


def replacement(study, domain):
    study = json.loads(json.dumps(study))
    columns, rows = domain['grid']['columns'], domain['grid']['rows']
    study['domain'] = {**domain, 'probes': [], 'sections': []}
    study['conditions']['boundaries'] = [
        {'edge': edge, 'start_index': 0, 'end_index_exclusive': count, 'condition': {'kind': 'wall'}}
        for edge, count in [('north', columns), ('east', rows), ('south', columns), ('west', rows)]]
    study['conditions']['initial'] = {key: [0] * (columns * rows)
                                      for key in ('depth_m', 'qx_m2_s', 'qy_m2_s')}
    manning = study['numerics']['manning']
    study['numerics']['manning'] = {'default': manning['default'], 'zones': [], 'zone_ids': []}
    return study


def inputs_for(archive, digest):
    from archive import physical_inputs
    provenance = archive.study['domain']['terrain_metadata']['provenance']
    if len(provenance) != 1 or provenance[0]['input_sha256'] != digest:
        raise ValueError('archive terrain source does not match the registered fixture')
    inputs = physical_inputs(archive.study)
    inputs['terrain'] = {**inputs['terrain'], 'file_name': 'Corrected.tif', 'sha256': digest}
    return inputs


def preflight(directory):
    from archive import run_study, write_json
    from scoring.evidence import pin
    for label, name in LABELS.items():
        (directory / name).write_bytes(raster(name == 'Corrected.tif'))
    corrected = sha((directory / 'Corrected.tif').read_bytes())
    root = directory / 'runs'
    root.mkdir()
    binary = Path(os.environ.get('HYDROFLOW_USAGE_BIN_DIR', 'target/ci')) / 'hydroflow-server'
    server = subprocess.Popen([str(binary), '--root', str(root), '--port', '0', '--studio-dir', 'front/dist'],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        base = server.stdout.readline().strip()
        if not base.startswith('http://127.0.0.1:'):
            raise ValueError('production server did not start: ' + server.stderr.read())
        try:
            upload(base, (directory / 'First.tif').read_bytes())
        except urllib.error.HTTPError as error:
            message = error.read().decode()
            if error.code != 400 or 'missing a vertical CRS or metre elevation units' not in message:
                raise
        else:
            raise ValueError('first terrain was not rejected')
        imported = upload(base, (directory / 'Corrected.tif').read_bytes())
        domain = request(base, 'studio/terrain/domain', {'artefact_sha256': imported['artefact_sha256'],
                         'bed': {'kind': 'assumption', 'description': BED}, 'block_size': 1})['domain']
        start = request(base, 'studio/examples/fictional-wave')
        saved = request(base, 'studio/studies', start)
        start_path = root / '.studio-studies' / (saved['id'] + '.json')
        (directory / 'start-study.json').write_bytes(start_path.read_bytes())
        reference = replacement(start, domain)
        write_json(directory / 'reference-study.json', reference)
    finally:
        server.terminate()
        server.wait(timeout=10)
    archive = run_study(root, directory / 'reference-study.json')
    run = archive.normalized(inputs_for(archive, corrected))
    fixture = {'schema_version': 1, 'synthetic': False, 'files': LABELS,
               'study_id': saved['id'], 'start_study': 'start-study.json',
               'missing_field': 'vertical CRS or metre elevation units',
               'corrected_file': 'Corrected.tif', 'corrected_sha256': corrected,
               'pins': {'corrected': pin(run)},
               'reference': {'runs': {'corrected': run},
                             'rejection': {'missing_field': 'vertical CRS or metre elevation units'}}}
    write_json(directory / 'fixture.json', fixture)
    return fixture


def capture(directory, root):
    from archive import Archive
    fixture = json.loads((directory / 'fixture.json').read_text())
    corrected = fixture['corrected_sha256']
    first = sha((directory / 'First.tif').read_bytes())
    if sha((directory / 'Corrected.tif').read_bytes()) != corrected:
        raise ValueError('fixture file changed')
    observations = (root.parent / 'browser-observations.jsonl').read_text().splitlines()
    rows = [json.loads(line) for line in observations]
    stage = 0
    launch_id = None
    seen_launches = set()
    for row in rows:
        launches = set(row.get('launches') or [])
        new_launches = launches - seen_launches
        seen_launches.update(launches)
        if stage == 0 and row.get('selected_file') == 'First.tif' and row.get('selected_sha256') == first:
            stage = 1
        if (stage == 1 and 'missing a vertical CRS or metre elevation units' in (row.get('rejection') or '')
                and any(item.get('sha256') == first and item.get('status') == 400
                        and not item.get('vertical_evidence') for item in row.get('terrain_imports', []))):
            stage = 2
        if (stage == 2 and row.get('selected_file') == 'Corrected.tif'
                and row.get('selected_sha256') == corrected):
            stage = 3
        if (stage == 3 and row.get('inspected_input_sha256') == corrected
                and any(item.get('sha256') == corrected and item.get('status') == 200
                        for item in row.get('terrain_imports', []))):
            stage = 4
        if stage == 4 and len(new_launches) == 1:
            launch_id = new_launches.pop()
            stage = 5
        if stage == 5 and row.get('monitor_id') == launch_id and row.get('monitor_state') == 'completed':
            stage = 6
        if stage == 5 and row.get('opened_run') == launch_id and row.get('opened_state') == 'completed':
            stage = 6
        if stage == 6:
            break
    if stage != 6:
        raise ValueError(f'incomplete observed recovery sequence (stage {stage})')
    archive = Archive(root / launch_id)
    run = archive.normalized(inputs_for(archive, corrected))
    return {'runs': {'corrected': run}, 'rejection': {'missing_field': fixture['missing_field']},
            'events': ['first_file_rejected', 'reason_shown', 'corrected_file_accepted',
                       'new_run_started', 'new_run_completed']}


def main():
    if len(sys.argv) not in (4, 5) or sys.argv[2] != 'recover-terrain':
        raise ValueError('usage: terrain.py preflight|capture recover-terrain FIXTURE_DIR [RUN_ROOT]')
    command, directory = sys.argv[1], Path(sys.argv[3])
    if not directory.is_absolute() or not directory.is_dir():
        raise ValueError('fixture directory must be an existing absolute directory')
    if command == 'preflight' and len(sys.argv) == 4:
        if any(directory.iterdir()):
            raise ValueError('fixture directory must be empty')
        result = preflight(directory)
    elif command == 'capture' and len(sys.argv) == 5:
        root = Path(sys.argv[4])
        if not root.is_absolute() or not root.is_dir():
            raise ValueError('run root must be an existing absolute directory')
        result = capture(directory, root)
    else:
        raise ValueError('invalid command')
    print(json.dumps(result, allow_nan=False))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, KeyError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
