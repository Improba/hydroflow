import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { performance } from 'node:perf_hooks'
import { gunzipSync } from 'node:zlib'
import { button, postResponse } from './compare-fixtures.mjs'
import { exactish, runPath, sha } from './read-export.mjs'
import { painted, quantities, shownCell, timeline } from './read-map.mjs'

const readCsv = String.raw`
import csv, json, sys

with open(sys.argv[1], newline="", encoding="utf-8") as source:
    data = csv.DictReader(source)
    rows = [row for row in data if row["source"] == "probe"
            and row["id"] == sys.argv[2] and row["quantity"] == "depth"]
json.dump(rows, sys.stdout)
`

const ms = start => Math.round(performance.now() - start)

function probeCell(grid, point) {
  const { columns, rows, cell_width_m: dx, cell_height_m: dy, origin_easting_m: x, origin_northing_m: y } = grid
  const centre = grid.pixel_registration === 'cell_centre'
  const west = x - (centre ? dx / 2 : 0)
  const north = grid.origin_corner === 'north_west' ? y + (centre ? dy / 2 : 0)
    : y + rows * dy - (centre ? dy / 2 : 0)
  const column = Math.floor((point.easting_m - west) / dx)
  const row = Math.floor((north - point.northing_m) / dy)
  assert.ok(column >= 0 && column < columns && row >= 0 && row < rows, 'Probe must resolve to a study cell')
  return {
    column, row,
    index: (grid.row_order === 'north_to_south' ? row : rows - 1 - row) * columns + column,
  }
}

async function archiveDepth(runRoot, archive, cell) {
  const { grid } = archive.study.domain
  const cells = grid.rows * grid.columns
  const artefacts = archive.manifest.artefacts.filter(entry => entry.kind === 'field')
  const fieldHashes = {}
  const maxima = new Float64Array(cells)
  const samples = []
  const frames = new Set()
  const directory = join(runRoot, archive.manifest.run_id)
  const depthMeta = JSON.parse(await readFile(join(directory, 'fields', 'depth', 'zarr.json')))
  assert.deepEqual(depthMeta.shape, [archive.frame_count, grid.rows, grid.columns])
  assert.equal(depthMeta.data_type, 'float64')

  for (const { path, sha256, size_bytes: size } of artefacts) {
    assert.ok(path.startsWith('fields/') && !path.split('/').includes('..'), path)
    const bytes = await readFile(join(directory, path))
    assert.equal(bytes.length, size, path)
    assert.equal(sha(bytes), sha256, path)
    fieldHashes[path] = sha256
    const frame = /^fields\/depth\/c\/(\d+)\/0\/0$/.exec(path)
    if (!frame) continue
    const index = Number(frame[1])
    assert.ok(index < archive.frame_count && !frames.has(index), path)
    const raw = gunzipSync(bytes)
    assert.equal(raw.length, cells * 8, path)
    samples[index] = raw.readDoubleLE(cell.index * 8)
    for (let i = 0; i < cells; i++) {
      const sample = raw.readDoubleLE(i * 8)
      if (!Number.isFinite(sample) || sample < 0) assert.fail(`Invalid depth in ${path}, cell ${i}`)
      if (sample > maxima[i]) maxima[i] = sample
    }
    frames.add(index)
  }
  assert.equal(frames.size, archive.frame_count)
  return { fieldHashes, maxima, samples }
}

function verifyPeakMap(bytes, archive, maxima) {
  const offset = 4 + bytes.readUInt32LE(0)
  const header = JSON.parse(bytes.subarray(4, offset))
  const { frame_count: frames, period_s: period, study, manifest } = archive
  assert.deepEqual(header, {
    run_id: manifest.run_id, field: 'depth', unit: 'm', grid: study.domain.grid, quality: 'complete',
    state: 'completed', frame_count: frames, expected_frame_count: frames, sampled_frame_count: frames,
    first_elapsed_s: 0, last_elapsed_s: (frames - 1) * period, period_s: period,
    start_time_utc: study.conditions.start_time_utc, dry_depth_m: study.numerics.dry_depth,
  })
  assert.equal(bytes.length, offset + maxima.length * 9)
  const counts = { dry: 0, wet: 0 }
  for (let i = 0; i < maxima.length; i++) {
    const maximum = maxima[i]
    const observed = bytes.readDoubleLE(offset + i * 8)
    if (observed !== maximum) assert.fail(`Peak map cell ${i}: ${observed}, expected ${maximum}`)
    const wet = maximum > study.numerics.dry_depth
    const state = bytes[offset + maxima.length * 8 + i]
    if (state !== (wet ? 2 : 1)) assert.fail(`Peak map cell ${i} has invalid wetness state ${state}`)
    counts[wet ? 'wet' : 'dry']++
  }
  return { header, counts, sha256: sha(bytes), cellsChecked: maxima.length }
}

async function exportProbe({ page, output, base, capture }, label, archive, probeId, samples) {
  const id = archive.manifest.run_id
  await button(page, 'Export').click()
  const dialog = page.getByRole('dialog', { name: 'Export run', exact: true })
  const created = postResponse(page, '/api/v1/exports')
  await button(dialog, 'Series CSV').click()
  const response = await created
  assert.equal(response.status(), 200)
  assert.deepEqual(response.request().postDataJSON(), { run_id: id, kind: 'series' })
  const { artifact, download_path: path } = await response.json()
  assert.equal(artifact.run_id, id)
  assert.equal(artifact.quality, 'complete')
  const link = dialog.getByRole('link', { name: 'Download series CSV', exact: true })
  await link.waitFor()
  await capture(label + '-series-export', link)
  const downloading = page.waitForEvent('download')
  await link.click()
  const download = await downloading
  assert.equal(download.url(), base + path)
  const file = label + '.series.csv'
  const destination = join(output, file)
  await download.saveAs(destination)
  const bytes = await readFile(destination)
  assert.equal(bytes.length, artifact.size_bytes)
  assert.equal(sha(bytes), artifact.sha256)
  await page.keyboard.press('Escape')
  await dialog.waitFor({ state: 'hidden' })
  const rows = JSON.parse(execFileSync('python3', ['-I', '-B', '-c', readCsv, destination, probeId],
    { encoding: 'utf8' }))
  assert.equal(rows.length, samples.length)
  for (const [i, row] of rows.entries()) {
    assert.equal(row.run_id, id)
    assert.equal(row.result_quality, 'complete')
    assert.equal(row.applicability, 'containing_cell')
    assert.equal(row.unit, 'm')
    assert.equal(Number(row.elapsed_s), i * archive.period_s)
    assert.ok(row.value !== '', 'Missing exported depth')
    exactish(Number(row.value), samples[i], 'Exported probe depth at ' + row.elapsed_s)
  }
  return { file, artifact, checkedDepthSamples: rows.length }
}

export async function inspectReadings(context, label, archive, probeId, archiveRoot) {
  const { page, capture } = context
  const { manifest, study } = archive
  const point = study.domain.probes.find(probe => probe.id === probeId)?.point
  assert.ok(point, 'Unknown probe: ' + probeId)
  const cell = probeCell(study.domain.grid, point)
  const start = performance.now()
  await page.getByRole('link', { name: 'Open results', exact: true }).click()
  await page.getByRole('heading', { name: study.name, exact: true }).waitFor()
  await page.locator('[data-testid="reading-quality"][data-quality="complete"]').waitFor()
  await page.getByText('Basemap off', { exact: true }).waitFor()
  await painted(page, 'canvas')
  const response = page.waitForResponse(item =>
    new URL(item.url()).pathname === runPath(manifest.run_id) + '/peaks/depth')
  await quantities(page).selectOption('peak_depth')
  const result = await response
  assert.equal(result.status(), 200)
  const interval = page.getByTestId('peak-interval')
  await interval.waitFor()
  assert.match(await interval.innerText(), /Maximum over saved frames/)
  await painted(page, 'canvas')
  await page.getByRole('combobox', { name: 'Observation', exact: true }).selectOption('probe:' + probeId)
  const peak = page.getByTestId('peak-depth')
  await peak.waitFor()
  const applicability = page.locator('[data-testid="probe-applicability"][data-status="outside_mask"]')
  await applicability.waitFor()
  await page.locator('.series-chart .chart-selected').waitFor()
  const display = ms(start)

  const verificationStart = performance.now()
  const { fieldHashes, maxima, samples } = await archiveDepth(archiveRoot, archive, cell)
  const map = verifyPeakMap(await result.body(), archive, maxima)
  const depth = maxima[cell.index]
  const frame = samples.indexOf(depth)
  const elapsed = frame * archive.period_s
  assert.ok(frame >= 0)
  exactish(Number(await peak.getAttribute('data-value')), depth, 'Probe peak depth')
  assert.equal(Number(await peak.getAttribute('data-elapsed')), elapsed)
  const cellLabel = await shownCell(page, cell.column, cell.row, depth, 'm')
  await peak.click()
  assert.equal(await timeline(page).inputValue(), String(frame))
  await page.locator(`[data-testid="selected-sample"][data-frame="${frame}"]`).waitFor()
  const reading = {
    probeId, cell, cellLabel, depth, frame, elapsed, samples, peakLabel: await peak.innerText(),
    applicability: await applicability.innerText(), interval: await interval.innerText(),
  }
  await capture(label + '-peak-map', page.getByRole('region', { name: 'Selected grid cell' }))
  await capture(label + '-probe-peak', peak)
  const series = await exportProbe(context, label, archive, probeId, samples)
  return { fieldHashes, map, reading, series, display, verification: ms(verificationStart) }
}
