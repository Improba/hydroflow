import assert from 'node:assert/strict'
import { csvAt, exactish, runPath } from './read-export.mjs'
import { assumedBed, probe, section, sectionColumn, sectionFirstRow, sectionLastRow } from './read-fixtures.mjs'
import { button, checkMissingPaint, checkUnverifiedMask, clickCell, painted, quantities, selectedFrame, shownCell, timeline } from './read-map.mjs'

const observation = page => page.getByRole('combobox', { name: 'Observation' })
const chart = page => page.locator('.series-chart')
const profileChart = page => page.locator('.profile-chart')

function returned(page, fixture, operation, target, id) {
  return page.waitForResponse(response => {
    const request = response.request()
    if (new URL(response.url()).pathname !== runPath(fixture.id) + '/' + operation || request.method() !== 'POST') return false
    const selection = request.postDataJSON()
    return selection.target === target && (id === undefined || selection.id === id)
  })
}

async function chooseObservation(page, fixture, target, id) {
  const [response] = await Promise.all([
    returned(page, fixture, 'series', target, id), observation(page).selectOption(target + ':' + id),
  ])
  assert.equal(response.status(), 200)
  const result = await response.json()
  assert.equal(result.source.run_id, fixture.id)
  assert.equal(result.source.quality, fixture.fields.artifact.quality)
  assert.equal(result.source.stored_frames, fixture.archive.frame_count)
  assert.equal(result.source.scheduled_frames, fixture.fields.data.metadata.scheduled_frames)
  assert.equal(result.source.start_time_utc, fixture.study.conditions.start_time_utc)
  assert.deepEqual(result.source.interval, {
    first_elapsed_s: 0, last_elapsed_s: (fixture.archive.frame_count - 1) * fixture.archive.period_s,
  })
  assert.equal(result.data.id, id)
  return result
}

async function showApplicability(page, expected, wording) {
  const badge = page.getByTestId('probe-applicability')
  await page.locator(`[data-testid="probe-applicability"][data-status="${expected.status}"]`).waitFor()
  if (expected.position) assert.equal(await badge.getAttribute('data-position'), expected.position)
  assert.match(await badge.innerText(), wording)
  return badge.innerText()
}

function compareProbeSeries(fixture, result) {
  assert.equal(result.data.kind, 'point')
  assert.equal(result.data.samples.length, fixture.archive.frame_count)
  const keys = { depth: 'depth_m', speed: 'speed_m_s', velocity_east: 'velocity_east_m_s', velocity_north: 'velocity_north_m_s' }
  for (const [i, sample] of result.data.samples.entries()) {
    assert.equal(sample.frame_index, i)
    assert.equal(sample.elapsed_s, i * fixture.archive.period_s)
    for (const [quantity, key] of Object.entries(keys)) {
      const csv = csvAt(fixture, 'probe', result.data.id, quantity, sample.elapsed_s)
      assert.equal(csv.unit, quantity === 'depth' ? 'm' : 'm/s')
      exactish(sample[key], csv.value, result.data.id + ' ' + quantity + ' at ' + sample.elapsed_s)
    }
  }
}

async function valueText(readout, label) {
  const entry = readout.locator('.chart-readings > div').filter({ has: readout.page().getByText(label, { exact: true }) })
  return entry.locator('dd').innerText()
}

async function shownValue(readout, label, expected, unit) {
  const text = await valueText(readout, label)
  if (expected === null) {
    assert.match(text, /missing|unavailable/i, label + ' has no visible gap')
  } else {
    assert.ok(unit.test(text), label + ' units: ' + text)
    const parsed = Number(text.replace(unit, '').replaceAll(',', '').replaceAll('−', '-').trim())
    exactish(parsed, expected, 'Visible ' + label, 5e-6)
  }
  return text
}

async function shownSeries(page, fixture, target, id, frame) {
  const readout = chart(page).locator(`.chart-selected[data-frame="${frame}"]`)
  await readout.waitFor()
  const elapsed = frame * fixture.archive.period_s
  const time = chart(page).locator('.chart-selected time')
  assert.equal(await time.getAttribute('datetime'), `PT${elapsed}S`)
  await page.locator(`[data-testid="selected-sample"][data-frame="${frame}"][data-elapsed="${elapsed}"]`).waitFor()
  await page.getByText(/Computed from stored fields.*No interpolation/).waitFor()
  const entries = target === 'probe'
    ? [['depth', 'Water depth', / m$/], ['speed', 'Speed', / m\/s$/],
      ['velocity_east', 'East velocity', / m\/s$/], ['velocity_north', 'North velocity', / m\/s$/]]
    : [['discharge', 'Signed discharge', / m(?:³|3)\/s$/]]
  const values = {}
  for (const [quantity, label, unit] of entries) {
    const csv = csvAt(fixture, target, id, quantity, elapsed)
    values[quantity] = await shownValue(readout, label, csv.value, unit)
  }
  await chart(page).locator('.plot-cursor-selected').waitFor()
  return values
}

async function clickPlot(page, fixture, frame, capture) {
  const area = chart(page).locator('.result-plot .u-over')
  await area.scrollIntoViewIfNeeded()
  const box = await area.boundingBox()
  // Ask for a time nearer the *next* frame, so nearest-neighbour or
  // interpolated reading fails this check against the preceding saved frame.
  const x = box.x + box.width * (frame + 0.7) / (fixture.archive.frame_count - 1)
  const y = box.y + box.height * 0.5
  await page.mouse.move(x, y)
  await chart(page).locator(`.chart-preview time[datetime="PT${frame * fixture.archive.period_s}S"]`).waitFor()
  assert.notEqual(await timeline(page).inputValue(), String(frame), 'Plot preview must leave the selected time intact')
  assert.match(await chart(page).locator('.chart-preview.chart-diagnostic .chart-status.diagnostic').innerText(), /Excluded \(inside mask\)/)
  await capture('plot-preview-between-saved-frames')
  await page.mouse.click(x, y)
}

async function checkPeakReading(page, fixture, quantity, summary) {
  const list = fixture.series.data.filter(row => row.source === 'probe' && row.id === probe && row.quantity === quantity)
  assert.equal(list.length, fixture.archive.frame_count)
  const expected = list.reduce((best, row) => Number(best.value) >= Number(row.value) ? best : row)
  const peak = page.getByTestId('peak-' + quantity)
  await peak.waitFor()
  const time = Number(expected.elapsed_s)
  exactish(Number(await peak.getAttribute('data-value')), Number(expected.value), 'Peak ' + quantity)
  assert.equal(await peak.getAttribute('data-elapsed'), expected.elapsed_s)
  const unit = quantity === 'depth' ? / m\b/ : / m\/s/
  assert.match(await peak.innerText(), unit)
  const frame = time / fixture.archive.period_s
  assert.equal(summary.frame_index, frame)
  assert.equal(summary.elapsed_s, time)
  exactish(summary.value, Number(expected.value), 'Earliest peak ' + quantity)
  return { frame, time, value: summary.value, text: await peak.innerText() }
}

async function checkCellDepthSummary(page, fixture, renderer) {
  const { grid, exclusion_mask: mask } = fixture.study.domain
  const frames = fixture.fields.data.arrays.depth
  const peaks = fixture.peaks.expected.depth
  const cell = peaks.findIndex(({ value }, i) => !mask.excluded[i] && value > frames[0][i] + 1e-8)
  const excluded = mask.excluded.indexOf(true)
  assert.ok(cell >= 0 && excluded >= 0)
  const pick = i => {
    const row = Math.floor(i / grid.columns)
    return clickCell(page, fixture, renderer, i % grid.columns,
      grid.row_order === 'north_to_south' ? row : grid.rows - row - 1)
  }

  await pick(cell)
  const frame = page.getByTestId('cell-frame-depth')
  await frame.getByText('Frame water depth at 0 s', { exact: true }).waitFor()
  const reading = await frame.locator('.cell-value').innerText()
  exactish(Number(reading.replaceAll(',', '').replace(/ m$/, '')), frames[0][cell], 'Frame depth', 5e-6)
  const peakFrame = frames.findIndex(depth => depth[cell] === peaks[cell].value)
  const summary = page.getByTestId('cell-saved-peak-depth')
  const peak = summary.locator('[data-value]')
  await peak.waitFor()
  assert.match(await summary.innerText(), /Saved peak water depth/)
  exactish(Number(await peak.getAttribute('data-value')), peaks[cell].value, 'Saved peak depth')
  const elapsed = peakFrame * fixture.archive.period_s
  assert.equal(Number(await peak.getAttribute('data-elapsed')), elapsed)
  assert.equal(await peak.innerText(), `${peaks[cell].value.toFixed(2)} m at ${elapsed} s`)

  await pick(excluded)
  await summary.getByText('Withheld for excluded cell', { exact: true }).waitFor()
  assert.equal(await peak.count(), 0)
}

async function checkSavedPointShortcut(page, fixture) {
  const viewport = page.viewportSize()
  await page.setViewportSize({ width: 390, height: 640 })
  try {
    const choices = page.getByRole('group', { name: 'Saved points' })
    const shortcut = choices.getByRole('button', { name: probe, exact: true })
    const [response] = await Promise.all([returned(page, fixture, 'series', 'probe', probe), shortcut.click()])
    assert.equal(response.status(), 200)
    const summary = page.getByRole('region', { name: 'Readings for ' + probe, exact: true })
    await summary.getByTestId('peak-depth').waitFor()
    await page.waitForFunction(() => {
      const active = document.activeElement
      const peak = active?.querySelector('[data-testid="peak-depth"]')
      const bounds = peak?.getBoundingClientRect()
      return bounds && bounds.top >= 0 && bounds.bottom <= innerHeight
        && bounds.left >= 0 && bounds.right <= innerWidth
    })
    await page.keyboard.press('PageDown')
    assert.equal(await observation(page).inputValue(), 'probe:' + probe)
    assert.equal(await shortcut.getAttribute('aria-pressed'), 'true')
  } finally {
    await page.setViewportSize(viewport)
  }
}

export async function checkPoint(ctx, fixture) {
  const { page, renderer, capture } = ctx
  await checkCellDepthSummary(page, fixture, renderer)
  await checkSavedPointShortcut(page, fixture)
  const witnesses = []
  for (const [id, expected, words] of [
    ['Mask boundary probe', { status: 'excluded', position: 'edge' }, /edge|boundar/i],
    ['Outside mask probe', { status: 'outside_mask' }, /outside (?:the )?(?:exclusion )?mask/i],
    [probe, { status: 'excluded', position: 'inside' }, /inside/i],
  ]) {
    const result = await chooseObservation(page, fixture, 'probe', id)
    assert.deepEqual(result.data.applicability, expected)
    compareProbeSeries(fixture, result)
    witnesses.push({ id, expected, shown: await showApplicability(page, expected, words) })
    assert.equal(await page.getByTestId('probe-peak-limit').count(), expected.status === 'outside_mask' ? 0 : 1)
    const diagnostic = chart(page).locator('.chart-selected.chart-diagnostic .chart-status.diagnostic')
    if (expected.position) assert.match(await diagnostic.innerText(), expected.position === 'edge' ? /Excluded \(mask edge\)/ : /Excluded \(inside mask\)/)
    else assert.equal(await diagnostic.count(), 0)
    await capture('probe-' + (expected.position ?? expected.status))
    if (id !== probe) continue
    await page.getByTestId('probe-peaks').waitFor()
    const peak = {
      depth: await checkPeakReading(page, fixture, 'depth', result.data.peaks.depth),
      speed: await checkPeakReading(page, fixture, 'speed', result.data.peaks.speed),
    }
    await page.getByTestId('peak-speed').click()
    await selectedFrame(page, fixture, peak.speed.frame)
    await shownSeries(page, fixture, 'probe', probe, peak.speed.frame)
    await capture('point-peak-jump')
    witnesses.at(-1).peak = peak
  }

  await quantities(page).selectOption('speed')
  await timeline(page).press('Home')
  await button(page, 'Next saved frame').click()
  await selectedFrame(page, fixture, 1)
  await shownSeries(page, fixture, 'probe', probe, 1)
  const frame1 = csvAt(fixture, 'probe', probe, 'speed', fixture.archive.period_s)
  await painted(page, renderer)
  await shownCell(page, 6, 5, frame1.value, frame1.unit)
  await capture('timeline-to-plot')

  const frame = 10
  await clickPlot(page, fixture, frame, capture)
  await selectedFrame(page, fixture, frame)
  await painted(page, renderer)
  const values = await shownSeries(page, fixture, 'probe', probe, frame)
  const elapsed = frame * fixture.archive.period_s
  const expected = csvAt(fixture, 'probe', probe, 'speed', elapsed)
  const planCell = await shownCell(page, 6, 5, expected.value, expected.unit)
  assert.notEqual(expected.value, frame1.value)
  await capture('plot-to-timeline-and-map')
  const keyboard = page.getByRole('slider', { name: 'Chart saved time' })
  await keyboard.press('ArrowRight')
  await selectedFrame(page, fixture, frame + 1)
  await painted(page, renderer)
  await shownSeries(page, fixture, 'probe', probe, frame + 1)
  await capture('chart-keyboard-next-sample')
  await keyboard.press('ArrowLeft')
  await selectedFrame(page, fixture, frame)
  for (const quantity of ['depth', 'velocity_east', 'velocity_north', 'extent']) {
    await quantities(page).selectOption(quantity)
    await painted(page, renderer)
    const csv = csvAt(fixture, 'probe', probe, quantity === 'extent' ? 'depth' : quantity, elapsed)
    const value = quantity === 'extent' ? csv.value > fixture.study.numerics.dry_depth ? 'Wet' : 'Dry' : csv.value
    await shownCell(page, 6, 5, value, csv.unit)
    await capture('cell-' + quantity)
  }
  await quantities(page).selectOption('speed')
  await painted(page, renderer)
  return { witnesses, values, frame, planCell }
}

export async function checkViewSwitch(ctx, fixture, point) {
  const { page, renderer, capture } = ctx
  const { frame, values, planCell } = point
  const expected = csvAt(fixture, 'probe', probe, 'speed', frame * fixture.archive.period_s)
  const selected = { status: 'excluded', position: 'inside' }
  for (const view of ['Relief', 'Plan']) {
    await button(page, view).click()
    if (renderer === 'canvas' && view === 'Relief') {
      await page.getByText(/Relief unavailable/).waitFor()
    }
    await painted(page, renderer, renderer === 'canvas' ? 'plan' : view.toLowerCase())
    assert.equal(await button(page, view).getAttribute('aria-pressed'), 'true')
    assert.equal(new URL(page.url()).hash, '#/run/' + fixture.id)
    assert.equal(await observation(page).inputValue(), 'probe:' + probe)
    assert.equal(await quantities(page).inputValue(), 'speed')
    await selectedFrame(page, fixture, frame)
    await showApplicability(page, selected, /inside/i)
    assert.deepEqual(await shownSeries(page, fixture, 'probe', probe, frame), values)
    assert.equal(await shownCell(page, 6, 5, expected.value, expected.unit), planCell)
    await capture(view === 'Plan' ? 'return-to-plan' : renderer === 'canvas' ? 'relief-canvas-fallback' : 'relief')
  }
}

function expectedSpan(fixture, index, frame) {
  const { grid, terrain } = fixture.study.domain
  const row = sectionFirstRow + index
  const cell = row * grid.columns + sectionColumn
  const { arrays } = fixture.fields.data
  const bed = terrain.elevation_m[cell]
  const depth = arrays.depth?.[frame][cell] ?? null
  const east = arrays.velocity_east[frame][cell]
  const north = arrays.velocity_north?.[frame][cell] ?? null
  const size = grid.cell_height_m
  const start = index === 0 ? 0 : (index - 0.5) * size
  const end = Math.min((sectionLastRow - sectionFirstRow) * size, (index + 0.5) * size)
  return {
    start, end, bed, depth, surface: depth > 0 ? bed + depth : null,
    east, north, speed: north === null ? null : Math.hypot(east, north),
    wetness: depth === null ? 'missing' : depth === 0 ? 'dry' : depth <= fixture.study.numerics.dry_depth ? 'thin_film' : 'wet',
  }
}

async function profileAt(ctx, fixture, frame, activate) {
  const { page } = ctx
  const [response] = await Promise.all([returned(page, fixture, 'profile', 'section', section), activate()])
  assert.equal(response.status(), 200)
  const reply = await response.json()
  assert.equal(reply.source.quality, fixture.fields.artifact.quality)
  assert.equal(reply.frame_index, frame)
  assert.equal(reply.elapsed_s, frame * fixture.archive.period_s)
  assert.equal(reply.spans.length, sectionLastRow - sectionFirstRow + 1)
  for (const [index, span] of reply.spans.entries()) {
    assert.deepEqual(span.cell, { column: sectionColumn, row: sectionFirstRow + index })
    const expected = expectedSpan(fixture, index, frame)
    for (const [key, value] of Object.entries({
      start_distance_m: expected.start, end_distance_m: expected.end, bed_m: expected.bed,
      surface_m: expected.surface, depth_m: expected.depth, velocity_east_m_s: expected.east,
      velocity_north_m_s: expected.north, speed_m_s: expected.speed,
    })) {
      if (value === null) assert.equal(span[key], null, key + ' unavailable')
      else exactish(span[key], value, `Profile span ${index} ${key}`)
    }
    assert.equal(span.wetness, expected.wetness)
  }
  return reply
}

async function shownProvenance(page, fixture) {
  assert.deepEqual(fixture.study.domain.terrain_metadata.bed, { kind: 'assumption', description: assumedBed })
  const provenance = profileChart(page).locator('.chart-provenance')
  await provenance.getByText('Assumed bed', { exact: true }).waitFor()
  await provenance.getByText(assumedBed, { exact: true }).waitFor()
  await provenance.getByText('Calculated water surface', { exact: true }).waitFor()
  await provenance.getByText('Bed elevation plus saved water depth.', { exact: true }).waitFor()
  return await provenance.innerText()
}

export async function checkSection(ctx, fixture, frame) {
  const { page, capture } = ctx
  const result = await chooseObservation(page, fixture, 'section', section)
  assert.equal(result.data.kind, 'section')
  assert.equal(result.data.samples.length, fixture.archive.frame_count)
  for (const [i, sample] of result.data.samples.entries()) {
    let discharge = 0
    for (let index = 0; index <= sectionLastRow - sectionFirstRow; index++) {
      const span = expectedSpan(fixture, index, i)
      // The fixture runs due south through cell centres, so the left normal
      // points east. The first and last spans are half a cell.
      discharge += (span.end - span.start) * span.depth * span.east
    }
    assert.equal(sample.frame_index, i)
    assert.equal(sample.elapsed_s, i * fixture.archive.period_s)
    const csv = csvAt(fixture, 'section', section, 'discharge', sample.elapsed_s)
    assert.equal(csv.unit, 'm3/s')
    exactish(sample.discharge_m3_s, csv.value, 'Section series at ' + sample.elapsed_s)
    exactish(csv.value, discharge, 'Independent section integral at ' + sample.elapsed_s)
  }
  const before = await shownSeries(page, fixture, 'section', section, frame)
  assert.notEqual(csvAt(fixture, 'section', section, 'discharge', frame * fixture.archive.period_s).value, 0)
  await capture('section-signed-discharge')

  await profileAt(ctx, fixture, frame, () => button(page, 'Profile').click())
  await profileChart(page).locator('.result-plot .u-over').waitFor()
  await page.getByRole('slider', { name: 'Profile span' }).press('End')
  const last = sectionLastRow - sectionFirstRow
  const readout = profileChart(page).locator(`.chart-selected[data-span="${last}"]`)
  await readout.waitFor()
  const provenance = await shownProvenance(page, fixture)
  let span = expectedSpan(fixture, last, frame)
  await shownValue(readout, 'Bed', span.bed, / m$/)
  await shownValue(readout, 'Water surface', span.surface, / m$/)
  await capture('section-profile')

  const next = frame + 1
  await profileAt(ctx, fixture, next, () => button(page, 'Next saved frame').click())
  await selectedFrame(page, fixture, next)
  await profileChart(page).locator(`.chart-selected time[datetime="PT${next * fixture.archive.period_s}S"]`).waitFor()
  await page.getByRole('slider', { name: 'Profile span' }).press('End')
  span = expectedSpan(fixture, last, next)
  await shownValue(readout, 'Water surface', span.surface, / m$/)
  assert.equal(await shownProvenance(page, fixture), provenance)
  await capture('profile-follows-saved-time')
  return { frame, values: before, lastSpan: span, provenance }
}

export async function checkDrawing(ctx, fixture) {
  const { page, renderer, capture } = ctx
  for (const [control, operation] of [['Draw section', 'series'], ['Draw profile', 'profile']]) {
    await button(page, control).click()
    await clickCell(page, fixture, renderer, sectionColumn, sectionFirstRow)
    const [response] = await Promise.all([
      returned(page, fixture, operation, 'segment'),
      clickCell(page, fixture, renderer, sectionColumn, sectionLastRow),
    ])
    assert.equal(response.status(), 200)
    const target = response.request().postDataJSON()
    assert.deepEqual(target.start, fixture.study.domain.sections[0].start)
    assert.deepEqual(target.end, fixture.study.domain.sections[0].end)
    await (operation === 'series' ? chart(page) : profileChart(page)).locator('.result-plot .u-over').waitFor()
    if (operation === 'profile') await shownProvenance(page, fixture)
    await capture('drawn-' + operation)
  }
}

export async function checkAbsentMask(ctx, fixture) {
  const { page, renderer, capture } = ctx
  const [response] = await Promise.all([
    returned(page, fixture, 'series', 'point'),
    clickCell(page, fixture, renderer, 6, 5),
  ])
  assert.equal(response.status(), 200)
  const expected = { status: 'unverified', reason: 'missing_mask' }
  assert.deepEqual((await response.json()).data.applicability, expected)
  await page.getByTestId('cell-saved-peak-depth').getByText('Exclusion mask unverified', { exact: true }).waitFor()
  const shown = await showApplicability(page, expected, /unverified.*no exclusion mask/i)
  const mapApplicability = await checkUnverifiedMask(page, await painted(page, renderer), /unverified.*no exclusion mask/i)
  await capture('probe-absent-mask')
  return { applicability: shown, mapApplicability }
}

export async function checkMissing(ctx, fixture) {
  const { page, renderer, capture } = ctx
  const result = await chooseObservation(page, fixture, 'probe', probe)
  const expected = { status: 'unverified', reason: 'registration' }
  assert.deepEqual(result.data.applicability, expected)
  const shown = await showApplicability(page, expected, /unverified/i)
  assert.match(shown, /registration/i)
  const mapApplicability = await checkUnverifiedMask(page, await painted(page, renderer), /unverified.*uncertain mask registration/i)
  assert.deepEqual(result.data.peaks, { depth: null, speed: null })
  const pointReadout = chart(page).locator('.chart-selected[data-frame="0"]')
  await shownValue(pointReadout, 'Water depth', null, / m$/)
  await shownValue(pointReadout, 'Speed', null, / m\/s$/)
  await capture('probe-uncertain-registration-missing-fields')
  const hatches = {}
  for (const quantity of ['peak_depth', 'peak_speed']) {
    await quantities(page).selectOption(quantity)
    const map = await painted(page, renderer)
    await page.getByText(/No saved samples/i).waitFor()
    await shownCell(page, 6, 5, 'Missing')
    hatches[quantity] = await checkMissingPaint(page, map, fixture, quantity.slice(5))
    await capture('missing-' + quantity)
  }
  const line = await chooseObservation(page, fixture, 'section', section)
  assert.ok(line.data.samples.length > 0 && line.data.samples.every(sample => sample.discharge_m3_s === null))
  const sample = csvAt(fixture, 'section', section, 'discharge', 0)
  assert.equal(sample.value, null)
  assert.equal(sample.applicability, 'missing_fields')
  await shownValue(chart(page).locator('.chart-selected[data-frame="0"]'), 'Signed discharge', null, / m(?:³|3)\/s$/)
  await capture('section-missing-discharge')
  await profileAt(ctx, fixture, 0, () => button(page, 'Profile').click())
  const profileReadout = profileChart(page).locator('.chart-selected[data-span="0"]')
  const provenance = await shownProvenance(page, fixture)
  await shownValue(profileReadout, 'Bed', expectedSpan(fixture, 0, 0).bed, / m$/)
  await shownValue(profileReadout, 'Water surface', null, / m$/)
  await capture('profile-missing-water-surface')
  return { applicability: shown, mapApplicability, missingCellColours: hatches, provenance }
}

export async function checkPartial(ctx, fixture) {
  const { page, renderer, capture } = ctx
  const { frame_count: count, period_s: period } = fixture.archive
  const quality = page.locator('[data-testid="reading-quality"][data-quality="partial"]')
  await quality.waitFor()
  assert.match(await quality.innerText(), /partial/i)
  await page.getByText('Interrupted', { exact: true }).first().waitFor()
  const result = await chooseObservation(page, fixture, 'probe', probe)
  await page.getByTestId('cell-saved-peak-depth').getByText('Unavailable for an incomplete run', { exact: true }).waitFor()
  compareProbeSeries(fixture, result)
  assert.equal(await timeline(page).isDisabled(), count === 1)
  if (count > 1) await timeline(page).press('End')
  const last = count - 1
  await selectedFrame(page, fixture, last)
  assert.equal(await button(page, 'Next saved frame').isDisabled(), true)
  await quantities(page).selectOption('peak_depth')
  await painted(page, renderer)
  assert.match(await page.getByTestId('peak-interval').innerText(), new RegExp(`0 to ${last * period} s`))
  await shownSeries(page, fixture, 'probe', probe, last)
  assert.match(await chart(page).locator('.chart-quality').innerText(), /partial/i)
  await shownCell(page, 6, 5, fixture.peaks.expected.depth[5 * fixture.study.domain.grid.columns + 6].value, 'm')
  assert.match(await chart(page).locator('.chart-selected .diagnostic').innerText(), /Incomplete archive/)
  const warning = page.getByTestId('cell-peak-limit')
  assert.match(await warning.innerText(), /Diagnostic only.*Excluded cell.*Incomplete record.*Do not compare/s)
  assert.match(await page.getByTestId('probe-peak-limit').innerText(), /Incomplete record.*Do not compare/)
  await capture('partial-peak-series-last-saved-frame')
  await chooseObservation(page, fixture, 'section', section)
  await shownSeries(page, fixture, 'section', section, last)
  await profileAt(ctx, fixture, last, () => button(page, 'Profile').click())
  assert.match(await profileChart(page).locator('.chart-quality').innerText(), /partial/i)
  const provenance = await shownProvenance(page, fixture)
  const readout = profileChart(page).locator('.chart-selected[data-span="0"]')
  const span = expectedSpan(fixture, 0, last)
  await shownValue(readout, 'Bed', span.bed, / m$/)
  await shownValue(readout, 'Water surface', span.surface, / m$/)
  await capture('partial-section-and-profile')
  return { storedFrames: count, scheduledFrames: result.source.scheduled_frames, lastElapsed: last * period, provenance }
}
