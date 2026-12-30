import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'

export const runPath = id => '/api/v1/studio/runs/' + id
export const sha = bytes => createHash('sha256').update(bytes).digest('hex')
export const post = (local, url, body) => local(url, {
  method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
})

const fields = ['depth', 'velocity_east', 'velocity_north']
const pythonReader = String.raw`
import csv, gzip, hashlib, io, json, struct, sys, zipfile

data = sys.stdin.buffer.read()
if sys.argv[1] == "series":
    result = list(csv.DictReader(io.StringIO(data.decode("utf-8"), newline="")))
else:
    with zipfile.ZipFile(io.BytesIO(data)) as package:
        metadata = json.loads(package.read("export.json"))
        for entry in metadata["field_artefacts"]:
            payload = package.read(entry["path"])
            assert len(payload) == entry["size_bytes"]
            assert hashlib.sha256(payload).hexdigest() == entry["sha256"]
        attributes = json.loads(package.read("fields/zarr.json"))["attributes"]
        arrays = {}
        for name in sys.argv[2:]:
            path = "fields/" + name
            if path + "/zarr.json" not in package.namelist():
                continue
            array = json.loads(package.read(path + "/zarr.json"))
            times, rows, columns = array["shape"]
            assert array["dimension_names"] == ["time", "y", "x"]
            assert times == metadata["stored_frames"]
            code = {"float64": "d", "float32": "f"}[array["data_type"]]
            arrays[name] = [
                struct.unpack("<" + str(rows * columns) + code,
                              gzip.decompress(package.read(f"{path}/c/{index}/0/0")))
                for index in range(times)
            ]
        result = dict(metadata=metadata, attributes=attributes, arrays=arrays)
json.dump(result, sys.stdout, allow_nan=False)
`

export async function exportRun(local, evidence, label, id, kind) {
  const { artifact, download_path } = await (await post(local, '/api/v1/exports', { run_id: id, kind })).json()
  assert.equal(artifact.run_id, id)
  assert.equal(artifact.kind, kind)
  const download = await local(download_path)
  const bytes = Buffer.from(await download.arrayBuffer())
  assert.equal(bytes.length, artifact.size_bytes)
  assert.equal(sha(bytes), artifact.sha256)
  assert.equal(download.headers.get('etag'), '"' + artifact.sha256 + '"')
  assert.equal(download.headers.get('hydroflow-result-quality'), artifact.quality)
  const file = 'read-' + label + (kind === 'fields' ? '-fields.zip' : '-series.csv')
  await writeFile(join(evidence, file), bytes)
  const output = execFileSync('python3', ['-I', '-B', '-c', pythonReader, kind, ...fields], {
    input: bytes, encoding: 'utf8', maxBuffer: 8 * 1024 * 1024,
  })
  return { file, artifact, data: JSON.parse(output) }
}

export function exactish(observed, expected, message, relative = 2e-15) {
  assert.equal(typeof expected, 'number', message)
  assert.ok(Number.isFinite(observed) && Math.abs(observed - expected) <= Math.abs(expected) * relative,
    `${message}: ${observed} vs ${expected}`)
}

export function savedFrame(arrays, quantity, frame) {
  const depth = arrays.depth?.[frame]
  if (quantity === 'extent') return depth
  if (quantity !== 'speed') return arrays[quantity]?.[frame]
  const east = arrays.velocity_east?.[frame]
  const north = arrays.velocity_north?.[frame]
  return east && north && east.map((value, cell) => Math.hypot(value, north[cell]))
}

export function reduceFields({ arrays, metadata }, grid, dry, quantity) {
  const indices = Array.from({ length: metadata.stored_frames }, (_, time) => time)
  const available = quantity === 'depth' ? arrays.depth : arrays.velocity_east && arrays.velocity_north
  return Array.from({ length: grid.rows * grid.columns }, (_, cell) => {
    if (indices.length === 0 || !available) return { value: 0, state: 0 }
    const saved = quantity === 'depth'
      ? indices.map(time => arrays.depth[time][cell])
      : indices.map(time => Math.hypot(arrays.velocity_east[time][cell], arrays.velocity_north[time][cell]))
    const state = arrays.depth ? (indices.some(time => arrays.depth[time][cell] > dry) ? 2 : 1) : 3
    return { value: Math.max(...saved), state }
  })
}

export async function checkPeakFields(local, fixture) {
  const { id, fields, study, archive } = fixture
  const { grid } = study.domain
  const { dry_depth: dry } = study.numerics
  const time = fields.data.attributes.time
  assert.equal(time.period_s, archive.period_s)
  assert.equal(time.frame_count, archive.frame_count)
  const expected = {}
  const reports = {}
  for (const field of ['depth', 'speed']) {
    const cells = reduceFields(fields.data, grid, dry, field)
    const bytes = Buffer.from(await (await local(runPath(id) + '/peaks/' + field)).arrayBuffer())
    const start = 4 + bytes.readUInt32LE(0)
    const meta = JSON.parse(bytes.subarray(4, start))
    const states = start + cells.length * 8
    assert.equal(bytes.length, start + cells.length * 9)
    const sampled = cells[0].state === 0 ? 0 : fields.data.metadata.stored_frames
    assert.deepEqual(meta, {
      run_id: id, field, unit: field === 'depth' ? 'm' : 'm/s', grid,
      start_time_utc: study.conditions.start_time_utc, quality: fields.artifact.quality, state: archive.manifest.state,
      frame_count: fields.data.metadata.stored_frames, expected_frame_count: fields.data.metadata.scheduled_frames,
      sampled_frame_count: sampled, first_elapsed_s: sampled ? 0 : null,
      last_elapsed_s: sampled ? (sampled - 1) * time.period_s : null,
      period_s: time.period_s, dry_depth_m: dry,
    })
    const counts = [0, 0, 0, 0]
    for (const [i, cell] of cells.entries()) {
      assert.equal(bytes[states + i], cell.state, field + ' state at cell ' + i)
      exactish(bytes.readDoubleLE(start + 8 * i), cell.value, field + ' peak at cell ' + i)
      counts[cell.state]++
    }
    expected[field] = cells
    reports[field] = { sha256: sha(bytes), metadata: meta, checkedCells: cells.length, cellsByState: counts }
  }
  return { expected, reports }
}

export function csvAt(fixture, source, id, quantity, time) {
  const rows = fixture.series.data.filter(row => row.source === source && row.id === id &&
    row.quantity === quantity && Number(row.elapsed_s) === time)
  assert.equal(rows.length, 1, `CSV ${source} ${id} ${quantity} at ${time}s`)
  return { ...rows[0], value: rows[0].value === '' ? null : Number(rows[0].value) }
}
