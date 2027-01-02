"""Terrain import parity using a constructed raster and an optional registered extract."""
import base64
import hashlib
import json
import os
import struct
import tomllib
import urllib.error
import zipfile
from pathlib import Path

CHUNK_ROUTE = '/api/v1/terrain/upload-chunk'
IMPORT_ROUTE = '/api/v1/terrain/import'
CHUNK_LIMIT = 512 * 1024
INPUT_LIMIT = 64 * 1024 * 1024
ROOT = Path(__file__).resolve().parents[3]
REAL_TILE = 'ign/lidar-hd-mnt/LHD_FXX_1003_6276_MNT_O_0M50_LAMB93_IGN69.tif'
ELEVATIONS = (41.25, -9999.0, 45.5, 47.0)
FIXTURE_OPTIONS = {
    'source': 'Synthetic registration fixture',
    'licence': 'Project test fixture',
    'source_date': '2026-01-01',
}


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def fixture_tiff():
    """Write one 2 x 2 uncompressed Float32 strip with registered GeoKeys."""
    raster = struct.pack('<4f', *ELEVATIONS)
    keys = [(1024, 1), (1025, 1), (3072, 2154), (3076, 9001), (4096, 5720), (4099, 9001)]
    directory = (1, 1, 0, len(keys), *(n for key, value in keys for n in (key, 0, 1, value)))
    tags = {
        256: (3, 'H', (2,)), 257: (3, 'H', (2,)), 258: (3, 'H', (32,)),
        259: (3, 'H', (1,)), 262: (3, 'H', (1,)), 273: (4, 'I', (0,)),
        277: (3, 'H', (1,)), 278: (4, 'I', (2,)), 279: (4, 'I', (len(raster),)),
        339: (3, 'H', (3,)), 33550: (12, 'd', (2.0, 2.0, 0.0)),
        33922: (12, 'd', (0.0, 0.0, 0.0, 650000.0, 7000000.0, 0.0)),
        34735: (3, 'H', directory), 42113: (2, 'c', tuple(bytes([byte]) for byte in b'-9999\0')),
    }
    extra_offset = 8 + 2 + len(tags) * 12 + 4
    entries = bytearray()
    extra = bytearray()
    for tag, (kind, encoding, values) in sorted(tags.items()):
        packed = struct.pack(f'<{len(values)}{encoding}', *values)
        entries += struct.pack('<HHI', tag, kind, len(values))
        if len(packed) > 4:
            entries += struct.pack('<I', extra_offset + len(extra))
            extra += packed + b'\0' * (len(packed) % 2)
        else:
            entries += packed.ljust(4, b'\0')
    strip_value = sorted(tags).index(273) * 12 + 8
    struct.pack_into('<I', entries, strip_value, extra_offset + len(extra))
    return b'II*\0' + struct.pack('<IH', 8, len(tags)) + entries + b'\0' * 4 + extra + raster


def upload_chunk(data, sha256, size, offset):
    return {'input_sha256': sha256, 'size_bytes': size, 'offset_bytes': offset,
            'data_base64': base64.b64encode(data).decode('ascii')}


def uploaded_import(upload, finish, data, options, *, chunk_size=CHUNK_LIMIT):
    sha256 = hashlib.sha256(data).hexdigest()
    for offset in range(0, len(data), chunk_size):
        chunk = data[offset:offset + chunk_size]
        result = upload(upload_chunk(chunk, sha256, len(data), offset))
        require(result == {'input_sha256': sha256, 'received_bytes': offset + len(chunk)}, result)
    return finish({'input_sha256': sha256, 'options': options})


def import_parity(command, roots, path, options_path, options, http, mcp, chunk_size):
    def finish_mcp(args):
        destination = roots[2] / 'terrain-imports'
        before = set(destination.glob('*.json'))
        plan = mcp.plan('import_terrain', args)
        require(set(destination.glob('*.json')) == before, 'terrain plan published an import')
        return mcp.execute('import_terrain', args, plan)

    data = path.read_bytes()
    cli = command('--root', roots[0], 'import-terrain', path, options_path)
    repeated = command('--root', roots[0], 'import-terrain', path, options_path)
    api = uploaded_import(lambda args: http(CHUNK_ROUTE, args), lambda args: http(IMPORT_ROUTE, args),
                          data, options, chunk_size=chunk_size)
    tool = uploaded_import(lambda args: mcp.call('upload_terrain_chunk', args), finish_mcp,
                           data, options, chunk_size=chunk_size)
    require(cli == repeated == api == tool, 'terrain import differs across repeated CLI, HTTP and MCP calls')
    require(set(cli) == {'artefact_path', 'artefact_sha256', 'report'}, cli.keys())
    require(cli['report']['provenance']['input_sha256'] == hashlib.sha256(data).hexdigest(),
            'terrain report input digest differs from the original file')
    require(cli['artefact_path'] == f"terrain-imports/{cli['artefact_sha256']}.json", cli['artefact_path'])
    for root in roots:
        with (root / cli['artefact_path']).open('rb') as artefact:
            require(hashlib.file_digest(artefact, 'sha256').hexdigest() == cli['artefact_sha256'], root)
    return cli


def reject_http(http, path, body, status, hint=None):
    try:
        http(path, body)
    except urllib.error.HTTPError as error:
        with error:
            require(error.code == status, (path, error.code, status))
            if hint is not None:
                message = json.load(error)['message']
                require(hint in message, (hint, message))
    else:
        raise AssertionError(f'negative request unexpectedly succeeded: {path}')


def reject_cli(command, root, source, options, hint):
    try:
        command('--root', root, 'import-terrain', source, options)
    except AssertionError as error:
        require(hint in str(error), error)
    else:
        raise AssertionError(f'negative source unexpectedly succeeded: {source}')


def negative_controls(work, command, source, options_path, http, mcp):
    oversize = work / 'oversized.tif'
    with oversize.open('wb') as sparse:
        sparse.truncate(INPUT_LIMIT + 1)
    rejected = work / 'rejected'
    reject_cli(command, rejected, oversize, options_path, 'byte limit')
    archive = work / 'escaping.zip'
    with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as zipped:
        zipped.writestr('../escaped.tif', source.read_bytes())
    reject_cli(command, rejected, archive, options_path, 'path')
    require(not (work / 'escaped.tif').exists(), 'the escaping member appeared on disk')
    require(not (rejected / 'terrain-imports').exists(), 'rejected files left a terrain artefact')

    outside = work / 'outside'
    outside.mkdir()
    (rejected / 'terrain-imports').symlink_to(outside, target_is_directory=True)
    reject_cli(command, rejected, source, options_path, 'terrain-imports')
    require(not list(outside.iterdir()), 'terrain import followed the storage symlink')

    sha256 = 'f' * 64
    first = upload_chunk(b'ab', sha256, 4, 0)
    import_args = {'input_sha256': sha256, 'options': FIXTURE_OPTIONS}
    path_args = dict(import_args, path=str(source))
    reject_http(http, IMPORT_ROUTE, path_args, 400, 'unknown field')
    tool = mcp.raw_call('plan', {'tool': 'import_terrain', 'arguments': path_args})
    require(tool['isError'] and 'unknown field' in tool['content'][0]['text'], tool)
    reject_http(http, CHUNK_ROUTE, dict(first, data_base64='***='), 400, 'base64')
    reject_http(http, CHUNK_ROUTE, dict(first, size_bytes=INPUT_LIMIT + 1), 400, 'upload size')
    too_large = upload_chunk(b'0' * (CHUNK_LIMIT + 1), sha256, INPUT_LIMIT, 0)
    reject_http(http, CHUNK_ROUTE, too_large, 400, '512 KiB')
    reject_http(http, CHUNK_ROUTE, dict(first, data_base64='0' * (2 * 1024 * 1024)), 413)
    reject_http(http, CHUNK_ROUTE, dict(first, offset_bytes=1), 400, 'offset zero')
    expected = {'input_sha256': sha256, 'received_bytes': 2}
    require(http(CHUNK_ROUTE, first) == http(CHUNK_ROUTE, first) == expected, 'chunk retry differs')
    reject_http(http, IMPORT_ROUTE, import_args, 400, 'finish uploading')
    reject_http(http, CHUNK_ROUTE, dict(first, data_base64='eHg='), 400, 'byte 2')
    require(http(CHUNK_ROUTE, upload_chunk(b'cd', sha256, 4, 2))['received_bytes'] == 4, 'partial upload')
    reject_http(http, IMPORT_ROUTE, import_args, 400, 'SHA-256 mismatch')
    reject_http(http, IMPORT_ROUTE, import_args, 400, 'upload terrain bytes')


def real_extract(work, roots, command, http, mcp, cache):
    manifest = tomllib.loads((ROOT / 'data/manifest.toml').read_text(encoding='utf-8'))
    dataset = next(dataset for dataset in manifest['dataset'] if dataset['id'] == 'reyran-gorge')
    entry = next(entry for entry in dataset['file'] if entry['path'] == REAL_TILE)
    path = cache / entry['path']
    require(path.stat().st_size == entry['bytes'], path)
    with path.open('rb') as raster:
        require(hashlib.file_digest(raster, 'sha256').hexdigest() == entry['sha256'], path)
    options = {
        'source': dataset['source'],
        'licence': dataset['license'],
        'source_date': '2025-03-13',
        'expected_sha256': entry['sha256'],
        'vertical_reference': {
            'epsg': 5720,
            'evidence': 'IGN LiDAR HD product metadata, LAMB93 IGN69 elevations in metres',
        },
    }
    options_path = work / 'ign-options.json'
    options_path.write_text(json.dumps(options), encoding='utf-8')
    imported = import_parity(command, roots, path, options_path, options, http, mcp, CHUNK_LIMIT)
    report = imported['report']
    require((report['horizontal_epsg'], report['vertical_epsg']) == (2154, 5720), report)
    grid = report['grid']
    require((grid['columns'], grid['rows']) == (2000, 2000), grid)
    require((grid['origin_easting_m'], grid['origin_northing_m']) == (1002999.75, 6276000.25), grid)
    require(grid['cell_width_m'] == grid['cell_height_m'] == 0.5, grid)
    quality = report['quality']
    require(quality['valid_cells'] + quality['missing_cells'] == 4_000_000, quality)
    print(f"\nRegistered tile `{path.name}`, `{entry['sha256']}`."
          " Acquisition 2022-06-14, edition 2025-03-13.")
    print(f"Repeated CLI imports, HTTP and MCP produced artefact `{imported['artefact_sha256']}`.")
    print('\n```json\n' + json.dumps(report, indent=2, ensure_ascii=False) + '\n```')


def draft_parity(work, command, http, mcp, artefact):
    """Make one study from the same answers through the three interfaces."""
    extent = {'min_easting_m': 650000, 'max_easting_m': 650004,
              'min_northing_m': 6999996, 'max_northing_m': 6999998}
    side = {'from_m': 6999996, 'to_m': 6999998}
    answers = {
        'name': 'Two cells', 'terrain': {'artefact_sha256': artefact, 'requested_extent': extent},
        'bed': {'kind': 'assumption', 'description': 'Heights used as the bed'},
        'river': {'edge': 'west', **side}, 'discharge_m3_s': {'series': [[0, 0], [30, 0.5], [60, 0.25]]},
        'outlet': {'edge': 'east', **side}, 'outflow': {'kind': 'free'},
        'start': {'kind': 'water', 'level_m': 46}, 'duration_s': 60, 'depth_threshold_m': 0.1,
        'places': [{'name': 'Mill', 'easting_m': 650001, 'northing_m': 6999997}],
    }
    friction = {'friction': {'kind': 'no_friction'}}
    first, second = work / 'answers.json', work / 'friction.json'
    first.write_text(json.dumps(answers), encoding='utf-8')
    second.write_text(json.dumps(friction), encoding='utf-8')
    cli = ('--root', work / 'cli', 'draft')
    created = command(*cli, 'create', first)
    command(*cli, 'answer', created['draft_id'], '1', second)
    finished = [command(*cli, 'finish', created['draft_id'], '2')]
    for call in (lambda name, args: http(f"/api/v1/drafts{'' if name == 'create' else '/' + name}", args),
                 lambda name, args: mcp.call(f'draft_{name}', args)):
        draft = call('create', {'answers': answers})
        draft['answers']['discharge_m3_s'] = answers['discharge_m3_s']  # MCP leaves the points out.
        require({**draft, 'draft_id': None} == {**created, 'draft_id': None}, 'drafts differ')
        require([item['answer'] for item in draft['missing']] == ['friction'], draft['missing'])
        change = {'draft_id': draft['draft_id'], 'version': 1, 'answers': friction}
        require(call('answer', change)['missing'] == [], 'the draft still misses an answer')
        finished.append(call('finish', {'draft_id': draft['draft_id'], 'version': 2}))
    require(finished[0] == finished[1] == finished[2], 'finished drafts differ')
    digest = finished[0]['resolved_study_sha256']
    study = json.loads((work / 'cli/.studio-studies' / f'{digest}.json').read_bytes())
    require(study['conditions']['initial']['depth_m'] == [0.5, 0.0], study)
    saved = {'study_sha256': digest}
    estimates = [command(*cli[:2], 'estimate', '--study', digest),
                 http('/api/v1/studies/estimate', saved), mcp.call('estimate', saved)]
    require(estimates[0] == estimates[1] == estimates[2], 'estimates by digest differ')
    require(command(*cli[:2], 'validate', '--study', digest) == study, 'CLI validation by digest differs')
    for run in (command(*cli[:2], 'run', '--study', digest), http('/api/v1/runs', saved)):
        require(run['resolved_study_sha256'] == digest, run)
    stale = {'draft_id': draft['draft_id'], 'version': 1, 'answers': friction}
    require('changed since you read it' in mcp.raw_call('draft_answer', stale)['content'][0]['text'], stale)


def verify_terrain(work, command, http, mcp):
    names = {tool['name'] for tool in mcp.rpc('tools/list', {})['tools']}
    require({'upload_terrain_chunk', 'import_terrain'} <= names, names)
    source = work / 'synthetic.tif'
    source.write_bytes(fixture_tiff())
    options_path = work / 'options.json'
    options_path.write_text(json.dumps(FIXTURE_OPTIONS), encoding='utf-8')
    roots = tuple(work / name for name in ('cli', 'http', 'mcp'))
    imported = import_parity(command, roots, source, options_path, FIXTURE_OPTIONS, http, mcp, 64)
    report = imported['report']
    require((report['horizontal_epsg'], report['vertical_epsg']) == (2154, 5720), report)
    expected_quality = {
        'valid_cells': 3, 'missing_cells': 1, 'rows_with_missing_cells': 1,
        'missing_extent': {'first_row': 0, 'last_row': 0, 'first_column': 1, 'last_column': 1},
        'no_data': {'kind': 'value', 'value': -9999.0}, 'min_elevation_m': 41.25, 'max_elevation_m': 47.0,
    }
    require(report['quality'] == expected_quality, report['quality'])
    artefact = json.loads((roots[0] / imported['artefact_path']).read_bytes())
    require(artefact == {'report': report, 'elevations_m': [41.25, None, 45.5, 47.0]}, artefact)
    draft_parity(work, command, http, mcp, imported['artefact_sha256'])
    negative_controls(work, command, source, options_path, http, mcp)
    print('\n## Terrain import parity\n')
    print(f"- Repeated CLI imports, HTTP and MCP matched synthetic artefact `{imported['artefact_sha256']}`.")
    print('- Verified no-data location and decoded elevations.')
    print('- One draft gave the same missing answers and the same study through CLI, HTTP and MCP.')
    print('- Rejected archive escapes, symlinks, oversized inputs, wrong chunk order and bad digests.')
    if cache := os.environ.get('HYDROFLOW_TERRAIN_CACHE'):
        real_extract(work, roots, command, http, mcp, Path(cache))
