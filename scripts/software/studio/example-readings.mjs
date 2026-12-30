import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { performance } from 'node:perf_hooks'
import { gunzipSync } from 'node:zlib'
import { archivedField, button, postResponse } from './compare-fixtures.mjs'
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

export async function inspectDepthLabel(locator, depth, elapsed) {
  const label = (await locator.innerText()).replace(/\s+/g, ' ').trim()
  const match = /(?:^|\s)([\d,]+\.\d{2}) m at ([\d,]+) s$/.exec(label)
  assert.ok(match, 'Expected a depth in metres with two decimals and a saved time: ' + label)
  assert.equal(match[1].replaceAll(',', ''), depth.toFixed(2))
  assert.equal(Number(match[2].replaceAll(',', '')), elapsed)
  return label
}

export async function checkExactDepth(locator, depth, elapsed) {
  const value = await locator.getAttribute('data-value')
  assert.ok(value, 'Missing exact saved depth')
  exactish(Number(value), depth, 'Exact saved depth')
  assert.equal(await locator.getAttribute('data-elapsed'), String(elapsed))
}

export async function inspectComparisonPeak(reading, depth, elapsed) {
  const display = reading.getByTestId('comparison-formatted-peak-depth')
  await display.waitFor()
  const label = await inspectDepthLabel(display, depth, elapsed)
  const disclosure = reading.getByText('Exact saved peak depth', { exact: true })
  await disclosure.click()
  const exact = reading.getByTestId('comparison-recorded-peak-depth')
  await exact.waitFor()
  await checkExactDepth(exact, depth, elapsed)
  assert.equal((await exact.innerText()).trim(), `${depth} m at ${elapsed} s`)
  await disclosure.click()
  return label
}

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

// SI legend bands for the controlled top-down map, checked against archived values.
const legends = {
  depth: { title: 'Water depth (m)', bins: [0.25, 1, 3], keys: ['<0.25', '0.25–1', '1–3', '≥3'],
    colours: ['a7ecd2', '56d5c7', '258dba', '2e60a9'] },
  speed: { title: 'Speed (m/s)', bins: [0.5, 1.5, 3], keys: ['<0.5', '0.5–1.5', '1.5–3', '≥3'],
    colours: ['ead9fa', 'bc98e5', '9062c6', '673b9b'] },
  extent: { title: 'Inundation extent', bins: [], keys: ['Inundated'], colours: ['62d8ef'] },
}

function rgb(hex) {
  return [0, 2, 4].map(offset => Number.parseInt(hex.slice(offset, offset + 2), 16))
}

function fieldBand(value, bins) {
  return bins.filter(limit => value >= limit).length
}

function gridProjection(grid, width, height) {
  const { columns, rows, cell_width_m: dx, cell_height_m: dy, origin_easting_m: x, origin_northing_m: y } = grid
  const halfCell = grid.pixel_registration === 'cell_centre'
  const scale = 0.88 * Math.min(width / (columns * dx), height / (rows * dy))
  const west = x - (halfCell ? dx / 2 : 0)
  const north = grid.origin_corner === 'north_west' ? y + (halfCell ? dy / 2 : 0)
    : y + rows * dy - (halfCell ? dy / 2 : 0)
  const left = (width - columns * dx * scale) / 2
  const top = (height - rows * dy * scale) / 2
  return {
    left, top, cellWidth: dx * scale, cellHeight: dy * scale,
    project: point => [left + (point.easting_m - west) * scale, top + (north - point.northing_m) * scale],
  }
}

function nearSegment(x, y, [[ax, ay], [bx, by]]) {
  const dx = bx - ax
  const dy = by - ay
  const fraction = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)))
  return Math.hypot(x - ax - fraction * dx, y - ay - fraction * dy) < 5
}

async function overlayAreas(canvas, { probes = [], sections = [] }, project) {
  const markers = probes.map(({ id, point }) => ({ id, centre: project(point) }))
  const lines = sections.map(({ id, start, end }) => {
    const [a, b] = [project(start), project(end)]
    markers.push({ id, centre: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] })
    return [a, b]
  })
  const widths = await canvas.evaluate((element, names) => {
    const context = element.getContext('2d')
    context.save()
    context.font = '600 12px system-ui, sans-serif'
    const widths = names.map(name => Math.min(160, context.measureText(name).width) + 14)
    context.restore()
    return widths
  }, markers.map(marker => marker.id))
  // Avoid the permanent labels, section strokes and selected probe marker.
  return (x, y) => lines.some(line => nearSegment(x, y, line)) ||
    markers.some(({ centre: [mx, my] }, i) => Math.abs(x - mx) <= widths[i] && y >= my - 68 && y <= my + 73)
}

async function mapWitnesses(canvas, study, depth, speed, maxima) {
  const size = await canvas.evaluate(element => ({ width: element.width, height: element.height,
    clientWidth: element.clientWidth, clientHeight: element.clientHeight }))
  assert.equal(size.width, size.clientWidth, 'Map witnesses use a one-pixel display scale')
  assert.equal(size.height, size.clientHeight, 'Map witnesses use a one-pixel display scale')
  const { grid, exclusion_mask: mask } = study.domain
  const { rows, columns } = grid
  const map = gridProjection(grid, size.width, size.height)
  const covered = await overlayAreas(canvas, study.domain, map.project)
  const groups = new Map()
  const dryDepth = study.numerics.dry_depth
  const available = { wet: false, dry: false }
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const index = (grid.row_order === 'north_to_south' ? row : rows - 1 - row) * columns + column
      if (mask?.excluded[index]) continue
      const wet = depth[index] > dryDepth
      const peakWet = maxima[index] > dryDepth
      available[wet ? 'wet' : 'dry'] = true
      const centreX = map.left + (column + 0.5) * map.cellWidth
      const centreY = map.top + (row + 0.5) * map.cellHeight
      const x = Math.floor(centreX)
      const y = Math.floor(centreY)
      if (Math.abs(x + 0.5 - centreX) >= 0.35 * map.cellWidth ||
          Math.abs(y + 0.5 - centreY) >= 0.35 * map.cellHeight) continue
      if (x + 0.5 - map.left < 3 || y + 0.5 - map.top < 3 ||
          map.left + columns * map.cellWidth - x < 3 || map.top + rows * map.cellHeight - y < 3 ||
          covered(x + 0.5, y + 0.5)) continue
      const bands = {
        depth: wet ? fieldBand(depth[index], legends.depth.bins) : null,
        speed: wet ? fieldBand(speed[index], legends.speed.bins) : null,
        extent: wet ? 0 : null,
        peak_depth: peakWet ? fieldBand(maxima[index], legends.depth.bins) : null,
      }
      for (const [field, band] of Object.entries(bands)) {
        const key = `${field}/${band}`
        if (!groups.has(key)) groups.set(key, [])
        groups.get(key).push({ index, row, column, x, y, band })
      }
    }
  }
  return { groups, available }
}

async function sampleCanvas(canvas, witnesses) {
  return canvas.evaluate((element, locations) => {
    const { width, height } = element
    const surface = new OffscreenCanvas(width, height)
    const context = surface.getContext('2d', { willReadFrequently: true })
    context.drawImage(element, 0, 0)
    const { data } = context.getImageData(0, 0, width, height)
    return locations.map(({ x, y }) => {
      const offset = (y * width + x) * 4
      return [...data.subarray(offset, offset + 3)]
    })
  }, witnesses.map(({ x, y }) => ({ x, y })))
}

async function inspectTimedMaps({ page, capture }, label, archive, archiveRoot, frame, cell, maxima) {
  const fixture = { ...archive, path: join(archiveRoot, archive.manifest.run_id) }
  const [depthFrame, eastFrame, northFrame] = await Promise.all(['depth', 'velocity_east', 'velocity_north']
    .map(name => archivedField(fixture, name, frame)))
  const depth = depthFrame.samples
  const speed = depth.map((_, i) => Math.hypot(eastFrame.samples[i], northFrame.samples[i]))
  const wet = depth[cell.index] > archive.study.numerics.dry_depth
  const readouts = { depth: [depth[cell.index], 'm'], speed: [speed[cell.index], 'm/s'],
    extent: [wet ? 'Wet' : 'Dry', ''], peak_depth: [maxima[cell.index], 'm'] }
  await quantities(page).selectOption('terrain')
  const terrain = await painted(page, 'canvas')
  const canvas = terrain.locator('canvas[data-renderer="canvas"]')
  const { groups, available } = await mapWitnesses(canvas, archive.study, depth, speed, maxima)
  const result = { frame, elapsed: frame * archive.period_s, available, archiveHashes: {
    depth: depthFrame.sha256, velocity_east: eastFrame.sha256, velocity_north: northFrame.sha256,
  }, fields: {} }
  const checks = Object.entries(readouts).map(([field, readout]) => {
    const cells = [...groups].filter(([key]) => key.startsWith(field + '/')).flatMap(([, group]) => {
      const count = Math.min(group.length, 24)
      return Array.from({ length: count }, (_, i) => group[Math.floor((i + 0.5) * group.length / count)])
    })
    return { field, readout, cells }
  })
  const ground = await sampleCanvas(canvas, checks.flatMap(({ cells }) => cells))
  let offset = 0
  for (const { field, readout, cells } of checks) {
    const specification = legends[field === 'peak_depth' ? 'depth' : field]
    const title = field === 'peak_depth' ? 'Peak depth (m)' : specification.title
    const palette = specification.colours.map(rgb)
    assert.ok(cells.length > 0, field + ' has no unobscured map witnesses')
    await quantities(page).selectOption(field)
    const map = await painted(page, 'canvas')
    const legend = map.getByRole('group', { name: 'Map legend', exact: true })
    for (const text of [title, ...specification.keys, 'Dry', 'Missing']) {
      await legend.getByText(text, { exact: true }).waitFor()
    }
    const swatches = await legend.locator('.studio-map-legend-values').first().locator('i')
      .evaluateAll(entries => entries.map(entry => getComputedStyle(entry).backgroundColor))
    assert.deepEqual(swatches, palette.map(channels => `rgb(${channels.join(', ')})`))
    const pixels = await sampleCanvas(canvas, cells)
    const witnesses = cells.map((cell, i) => {
      const groundPixel = ground[offset + i]
      const expected = cell.band === null ? groundPixel
        : palette[cell.band].map((channel, j) => Math.round((242 * channel + 13 * groundPixel[j]) / 255))
      const observed = pixels[i]
      assert.ok(observed.every((value, j) => Math.abs(value - expected[j]) <= 3),
        `${field}, row ${cell.row + 1}, column ${cell.column + 1}: ${observed}, expected ${expected}`)
      return { ...cell, rgb: observed }
    })
    assert.equal(await timeline(page).inputValue(), String(frame))
    offset += cells.length
    const drySamples = witnesses.filter(cell => cell.band === null).length
    if (field !== 'peak_depth') {
      if (available.dry) assert.ok(drySamples > 0, field + ' has no dry witness')
      if (available.wet) assert.ok(drySamples < cells.length, field + ' has no wet witness')
    }
    result.fields[field] = {
      legend: await legend.innerText(), drySamples, wetSamples: cells.length - drySamples, witnesses,
      selectedCell: await shownCell(page, cell.column, cell.row, ...readout),
    }
    await capture(label + '-map-' + field, legend.getByText(title, { exact: true }))
  }
  return result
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
  await checkExactDepth(peak, depth, elapsed)
  const peakLabel = await inspectDepthLabel(peak, depth, elapsed)
  const disclosure = page.getByTestId('probe-peaks').getByText('Exact saved peak depth', { exact: true })
  await disclosure.click()
  const exact = page.getByTestId('recorded-peak-depth-exact')
  await exact.waitFor()
  await checkExactDepth(exact, depth, elapsed)
  const exactPeakLabel = await exact.innerText()
  assert.equal(exactPeakLabel.trim(), `${depth} m at ${elapsed} s`)
  await disclosure.click()
  const cellLabel = await shownCell(page, cell.column, cell.row, depth, 'm')
  await peak.click()
  assert.equal(await timeline(page).inputValue(), String(frame))
  await page.locator(`[data-testid="selected-sample"][data-frame="${frame}"]`).waitFor()
  const reading = {
    probeId, cell, cellLabel, depth, frame, elapsed, samples, peakLabel, exactPeakLabel,
    applicability: await applicability.innerText(), interval: await interval.innerText(),
  }
  await capture(label + '-peak-map', page.getByRole('region', { name: 'Selected grid cell' }))
  await capture(label + '-probe-peak', peak)
  const timedMaps = await inspectTimedMaps(context, label, archive, archiveRoot, frame, cell, maxima)
  const series = await exportProbe(context, label, archive, probeId, samples)
  return { fieldHashes, map, reading, timedMaps, series, display, verification: ms(verificationStart) }
}
