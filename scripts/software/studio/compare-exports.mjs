import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { archivedField, button, cli, postResponse, probes } from './compare-fixtures.mjs'
import { sha } from './read-export.mjs'

const readDownload = String.raw`
import csv, hashlib, io, json, sys, zipfile

data = sys.stdin.buffer.read()
if sys.argv[1] == "series":
    result = list(csv.DictReader(io.StringIO(data.decode("utf-8"), newline="")))
else:
    with zipfile.ZipFile(io.BytesIO(data)) as package:
        names = package.namelist()
        assert names[0] == "export.json"
        assert len(names) == len(set(names))
        result = {
            "metadata": json.loads(package.read("export.json")),
            "entries": {name: {
                "size_bytes": package.getinfo(name).file_size,
                "sha256": hashlib.sha256(package.read(name)).hexdigest(),
            } for name in names[1:]},
        }
json.dump(result, sys.stdout)
`

function analyse(bytes, kind) {
  return JSON.parse(execFileSync('python3', ['-I', '-B', '-c', readDownload, kind], { input: bytes }))
}

async function verifySeries(bytes, fixture) {
  const rows = analyse(bytes, 'series')
  const [metadata] = rows
  assert.equal(metadata.source, 'run')
  for (const row of rows) {
    assert.equal(row.run_id, fixture.id)
    assert.equal(row.run_state, fixture.manifest.state)
    assert.equal(row.result_quality, fixture.quality)
    assert.equal(row.start_time_utc, fixture.study.conditions.start_time_utc)
    assert.equal(Number(row.stored_frames), fixture.frame_count)
    assert.equal(row.projected_crs, 'EPSG:' + fixture.study.domain.projected_crs.epsg)
  }
  const depthRows = rows.filter(row => row.source === 'probe' &&
    row.id === probes.clear.id && row.quantity === 'depth')
  assert.equal(depthRows.length, fixture.frame_count)
  const { columns } = fixture.study.domain.grid
  const cell = probes.clear.row * columns + probes.clear.column
  for (const [index, row] of depthRows.entries()) {
    const { samples } = await archivedField(fixture, 'depth', index)
    assert.equal(row.unit, 'm')
    assert.equal(row.applicability, 'containing_cell')
    assert.equal(Number(row.elapsed_s), index * fixture.period_s)
    assert.ok(row.value !== '')
    assert.equal(Number(row.value), samples[cell])
  }
  return { rows: rows.length, checkedDepthSamples: depthRows.length, metadata }
}

async function verifyPackage(bytes, fixture, kind) {
  const { metadata, entries } = analyse(bytes, kind)
  assert.equal(metadata.run_id, fixture.id)
  assert.equal(metadata.kind, kind)
  assert.equal(metadata.state, fixture.manifest.state)
  assert.equal(metadata.quality, fixture.quality)
  assert.equal(metadata.model, fixture.study.model)
  assert.equal(metadata.resolved_study_sha256, fixture.manifest.resolved_study_sha256)
  assert.equal(metadata.stored_frames, fixture.frame_count)
  assert.equal(metadata.scheduled_frames, 1 + fixture.study.conditions.duration_s / fixture.period_s)
  const inventory = fixture.manifest.artefacts
  const expected = {}
  if (kind === 'fields') {
    const fields = inventory.filter(entry => entry.kind === 'field')
    assert.deepEqual(metadata.field_artefacts, fields)
    for (const { path, size_bytes, sha256 } of fields) expected[path] = { size_bytes, sha256 }
  } else {
    for (const { path, size_bytes, sha256 } of inventory) expected['run/' + path] = { size_bytes, sha256 }
    const manifest = await readFile(join(fixture.path, 'manifest.json'))
    expected['run/manifest.json'] = { size_bytes: manifest.length, sha256: sha(manifest) }
  }
  assert.deepEqual(entries, expected)
  return { metadata, checkedEntries: Object.keys(entries).length }
}

async function checkExport(env, page, dialog, capture, fixture, kind, label, linkLabel) {
  const created = postResponse(page, '/api/v1/exports')
  await button(dialog, label).click()
  const response = await created
  assert.ok(response.ok())
  assert.deepEqual(response.request().postDataJSON(), { run_id: fixture.id, kind })
  const { artifact, download_path: path } = await response.json()
  assert.equal(artifact.quality, fixture.quality)
  assert.equal(artifact.state, fixture.manifest.state)
  assert.equal(artifact.kind, kind)
  assert.equal(artifact.run_id, fixture.id)
  const link = dialog.getByRole('link', { name: linkLabel, exact: true })
  await link.waitFor()
  assert.equal(await link.getAttribute('href'), path)
  await capture('export-' + fixture.quality + '-' + kind)
  const downloading = page.waitForEvent('download')
  await link.click()
  const download = await downloading
  assert.equal(download.url(), env.base + path)
  assert.equal(download.suggestedFilename(), artifact.filename)
  const file = 'compare-' + artifact.filename
  const output = join(env.evidence, file)
  await download.saveAs(output)
  const bytes = await readFile(output)
  assert.equal(bytes.length, artifact.size_bytes)
  assert.equal(sha(bytes), artifact.sha256)

  const http = await env.local(path)
  assert.equal(http.headers.get('etag'), '"' + artifact.sha256 + '"')
  assert.equal(http.headers.get('hydroflow-result-quality'), artifact.quality)
  assert.equal(http.headers.get('content-type'), artifact.media_type)
  assert.deepEqual(Buffer.from(await http.arrayBuffer()), bytes)

  const cliOutput = join(env.evidence, 'cli-' + artifact.filename)
  assert.deepEqual(cli(env.target, env.root, 'export', kind, fixture.id, cliOutput), artifact)
  assert.deepEqual(await readFile(cliOutput), bytes)
  const content = kind === 'series' ? await verifySeries(bytes, fixture) : await verifyPackage(bytes, fixture, kind)
  return { file, artifact, content }
}

export async function checkExports(env, page, capture, fixture, { seriesOnly = false } = {}) {
  await page.goto(env.base + '/#/run/' + fixture.id)
  await page.getByRole('heading', { name: fixture.study.name, exact: true }).waitFor()
  await button(page, 'Export').click()
  const dialog = page.getByRole('dialog', { name: 'Export run', exact: true })
  await dialog.waitFor()
  await capture('export-' + fixture.quality + '-dialog')
  const kinds = [
    ['series', 'Series CSV', 'Download series CSV'],
    ['fields', 'Fields Zarr', 'Download fields Zarr'],
    ['study', 'Replay package', 'Download replay package'],
  ]
  const results = {}
  for (const [kind, label, linkLabel] of seriesOnly ? kinds.slice(0, 1) : kinds) {
    results[kind] = await checkExport(env, page, dialog, capture, fixture, kind, label, linkLabel)
  }
  await page.keyboard.press('Escape')
  await dialog.waitFor({ state: 'hidden' })
  return results
}
