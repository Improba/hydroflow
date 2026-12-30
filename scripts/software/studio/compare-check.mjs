import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import {
  archivedField, button, cli, copyAndRun, makeComparisonFixtures, openComparison, postResponse, probes, selectRuns,
} from './compare-fixtures.mjs'
import { inspectComparisonPeak } from './example-readings.mjs'
import { checkExports } from './compare-exports.mjs'
import { checkSummaryLayouts } from './compare-layout.mjs'
import { checkAdditionalStates } from './compare-states.mjs'
import { checkSharedFrames, clickMapCell, mapPane, probePanel, probePicker, timeline } from './compare-maps.mjs'
import { sha } from './read-export.mjs'

const diffPlot = page => page.getByTestId('comparison-probe-difference')
const summary = page => page.getByTestId('comparison-summary')
const peakDifference = page => page.getByTestId('comparison-peak-depth-difference')

async function checkAssumptions(page, left, right, capture) {
  const assumptions = page.getByTestId('assumption-differences')
  const rows = assumptions.locator(':scope > tbody > tr[data-setting]')
  const depth = rows.and(page.locator('[data-setting="conditions.initial.depth_m"]'))
  await depth.waitFor()
  assert.equal(await rows.count(), 1)
  await depth.getByRole('rowheader', { name: /^Initial water depth \(m\)/ }).waitFor()
  const a = left.study.conditions.initial.depth_m
  const b = right.study.conditions.initial.depth_m
  const { columns, row_order: order } = left.study.domain.grid
  assert.equal(order, 'north_to_south')
  const changed = a.flatMap((value, i) => value === b[i] ? [] : [{
    index: i,
    row: Math.floor(i / columns) + 1,
    column: i % columns + 1,
    a: value,
    b: b[i],
  }])
  const increase = changed.filter(entry => entry.b > entry.a)
  const decrease = changed.filter(entry => entry.b < entry.a)
  assert.equal(increase.length, 8)
  assert.equal(decrease.length, 8)
  await depth.getByText(`${changed.length} changed cells`, { exact: true }).waitFor()
  assert.deepEqual(await depth.locator(':scope > td').allInnerTexts(),
    [`${a.length} cells recorded`, `${b.length} cells recorded`])
  const detail = assumptions.locator('[data-list="conditions.initial.depth_m"]')
  const disclose = detail.locator('summary').and(page.getByText(
    `Inspect ${changed.length} changed cells`, { exact: true }))
  const list = detail.getByTestId('assumption-change-list')
  const preview = detail.getByTestId('assumption-change-preview')

  async function checkRows(table, entries) {
    await table.locator(`tr[data-entry="${entries[0].index}"]`).waitFor()
    const detailRows = table.locator('tr[data-entry]')
    assert.equal(await detailRows.count(), entries.length)
    const checked = []
    for (const [i, entry] of entries.entries()) {
      const row = detailRows.nth(i)
      assert.equal(await row.getAttribute('data-entry'), String(entry.index))
      const [position] = (await row.getByRole('rowheader').innerText()).split('\n')
      assert.equal(position, `Row ${entry.row}, column ${entry.column}`)
      const values = {}
      for (const side of ['a', 'b']) {
        const cell = row.locator(`td[data-side="${side}"]`)
        values[side] = await cell.innerText()
        assert.equal(await cell.getAttribute('data-value'), String(entry[side]))
        assert.equal(values[side], `${entry[side]} m`)
      }
      checked.push({ ...entry, position, displayed: values })
    }
    return checked
  }

  await detail.getByText(`Two of ${changed.length} changed cells`, { exact: true }).waitFor()
  assert.ok(await list.isHidden())
  const examples = await checkRows(preview, [increase[0], decrease[0]])
  await disclose.click()
  await preview.waitFor({ state: 'hidden' })
  const next = button(detail, 'Next page')
  const previous = button(detail, 'Previous page')
  const first = await checkRows(list, changed.slice(0, 12))
  assert.ok(await previous.isDisabled())
  await capture('assumptions-changes-first-page')
  await next.click()
  const second = await checkRows(list, changed.slice(12))
  assert.ok(await next.isDisabled())
  await capture('assumptions-changes-last-page')
  await previous.click()
  await list.locator(`tr[data-entry="${changed[0].index}"]`).waitFor()
  await disclose.click()
  await list.waitFor({ state: 'hidden' })
  await preview.waitFor()
  return { changed: [...first, ...second], examples, pages: 2 }
}

async function checkMaskAssumption(page, left, right, capture) {
  const registered = left.study.domain.exclusion_mask
  assert.equal(registered.registration.kind, 'registered')
  assert.equal(right.study.domain.exclusion_mask, undefined)
  const mask = page.getByTestId('assumption-differences').locator('tr[data-setting="domain.exclusion_mask"]')
  await mask.waitFor()
  const cells = mask.locator(':scope > td')
  const original = cells.nth(0)
  await original.getByText('Registered exclusion mask', { exact: true }).waitFor()
  await cells.nth(1).getByText('No exclusion mask', { exact: true }).waitFor()
  const excluded = registered.excluded.filter(Boolean).length
  await original.getByText(`${excluded} of ${registered.excluded.length} cells excluded`, { exact: true }).waitFor()
  const disclose = original.locator('summary').and(page.getByText('Mask details', { exact: true }))
  await disclose.click()
  await original.getByText(registered.provenance.source, { exact: true }).waitFor()
  await original.getByText(registered.provenance.description, { exact: true }).waitFor()
  await original.getByText(`EPSG:${registered.registration.projected_crs.epsg}`, { exact: true }).waitFor()
  const text = await mask.innerText()
  assert.doesNotMatch(text, /[{}]|"(?:registration|provenance|excluded)"/)
  await capture('assumptions-mask-details')
  await disclose.click()
  return text
}

async function checkAggregate(env, page, response, left, right) {
  assert.equal(response.status(), 200)
  const fromCli = cli(env.target, env.root, 'compare', left.id, right.id)
  assert.deepEqual((await response.json()).comparison, fromCli)
  assert.equal(fromCli.frame_count, left.frame_count)
  assert.equal(fromCli.left_quality, left.quality)
  assert.equal(fromCli.right_quality, right.quality)
  const table = summary(page)
  await table.waitFor()
  const rows = table.locator('tbody tr')
  assert.equal(await rows.count(), fromCli.variables.length)
  const displayed = []
  for (const [i, field] of fromCli.variables.entries()) {
    const row = rows.nth(i)
    const cells = await row.locator('th, td').allInnerTexts()
    const exact = [field.max_absolute_difference, field.mean_absolute_difference, field.signed_bias].map(String)
    // Each number is user-visible at the full precision printed by the CLI.
    assert.equal(await row.getAttribute('data-field'), field.name)
    assert.deepEqual(cells.slice(-3), exact, field.name)
    assert.ok(cells.includes(String(field.sample_count)), field.name)
    displayed.push({ field: field.name, cells })
  }
  assert.ok(fromCli.variables.find(({ name }) => name === 'depth').max_absolute_difference > 0)
  return { cli: fromCli, displayed }
}

async function applicability(page, expected) {
  const badges = probePanel(page).getByTestId('probe-applicability')
  for (const [i, { status, position, wording }] of expected.entries()) {
    const selected = badges.nth(i).and(page.locator(`[data-status="${status}"]`))
    await selected.waitFor()
    if (position) assert.equal(await selected.getAttribute('data-position'), position)
    assert.match(await selected.innerText(), wording)
  }
  assert.equal(await badges.count(), expected.length)
  return badges.allInnerTexts()
}

async function withheldPlot(page) {
  const panel = diffPlot(page)
  await panel.getByText(/withheld/i).waitFor()
  assert.equal(await panel.locator('.uplot, .chart-selected').count(), 0)
  assert.equal(await peakDifference(page).count(), 0)
  return panel.innerText()
}

const clearProbe = { status: 'outside_mask', wording: /Outside exclusion mask/ }

async function checkSignedPeakDifference(page, probe, runs, peaks) {
  const [nameA, nameB] = runs.map(run => run.study.name)
  assert.notEqual(nameA, nameB, 'The fixture study names must distinguish the two sides')
  await probePicker(page).selectOption(probe)

  const output = peakDifference(page)
  await output.waitFor()
  const delta = peaks[1].value - peaks[0].value
  const sign = delta > 0 ? '+' : ''
  const shown = await output.innerText()
  assert.equal(shown, `${sign}${new Intl.NumberFormat('en-GB', { maximumSignificantDigits: 9 }).format(delta)} m`)
  assert.equal(await output.getAttribute('aria-label'), `Saved peak depth difference, B minus A: ${sign}${delta} m`)
  assert.equal(await output.getAttribute('data-value'), String(delta))
  const depthPeak = page.locator('.comparison-peak-delta').filter({ has: output })
  await depthPeak.getByText(delta < 0 ? 'Lower in B' : 'Higher in B', { exact: true }).waitFor()

  const sideLabels = []
  for (const [side, name] of [['A', nameA], ['B', nameB]]) {
    const reading = probePanel(page).locator(`.comparison-probe-reading[data-side="${side.toLowerCase()}"]`)
    const heading = reading.locator(':scope > strong')
    assert.ok(await heading.isVisible(), `Run ${side} needs a visible study label`)
    const label = await heading.innerText()
    assert.equal(label, `Run ${side} · ${name}`)
    sideLabels.push(label)
  }
  const caption = diffPlot(page).locator('.comparison-probe-order')
  assert.ok(await caption.isVisible(), 'The named subtraction order must be visible')
  const subtraction = await caption.innerText()
  assert.equal(subtraction, `The signed difference is Run B (${nameB}) minus Run A (${nameA}).`)
  return { delta, shown, sideLabels, subtraction }
}

async function checkPeakDifference(page, left, right, capture) {
  const { id, row, column } = probes.negative
  const cell = row * left.study.domain.grid.columns + column
  const runs = [left, right]
  const series = await Promise.all(runs.map(run =>
    Promise.all(Array.from({ length: run.frame_count }, (_, frame) => archivedField(run, 'depth', frame)))))
  const samples = series.map(frames => frames.map(({ samples }) => samples[cell]))
  const peaks = samples.map((values, i) => {
    const value = Math.max(...values)
    return { value, elapsed: values.indexOf(value) * runs[i].period_s }
  })
  const delta = peaks[1].value - peaks[0].value
  const simultaneous = samples[1].map((value, i) => value - samples[0][i])
  assert.notEqual(peaks[0].elapsed, peaks[1].elapsed)
  assert.ok(delta < 0 && !simultaneous.includes(delta))

  const signed = await checkSignedPeakDifference(page, id, runs, peaks)
  for (const [i, side] of ['a', 'b'].entries()) {
    const reading = page.locator(`[data-side="${side}"]`)
    const { value, elapsed } = peaks[i]
    await inspectComparisonPeak(reading, value, elapsed)
  }
  await timeline(page).press('End')
  await diffPlot(page).locator(`.chart-selected[data-frame="${left.frame_count - 1}"]`).waitFor()
  assert.equal(await peakDifference(page).innerText(), signed.shown)
  await capture('saved-peak-difference')
  await timeline(page).press('Home')
  return {
    probe: id, samples, peaks, simultaneous, ...signed,
    frameSha256: series.map(frames => frames.map(({ sha256 }) => sha256)),
  }
}

async function checkExclusions(page, left, capture) {
  const result = {}
  for (const [name, position, wording] of [
    ['excluded', 'inside', /Inside the exclusion mask/], ['edge', 'edge', /On the mask edge/],
  ]) {
    await probePicker(page).selectOption(probes[name].id)
    const decision = { status: 'excluded', position, wording }
    result[name] = { applicability: await applicability(page, [decision, decision]), plot: await withheldPlot(page) }
    if (name === 'excluded') {
      await clickMapCell(page, left, 'comparison-difference-map', 0, probes.excluded.column, probes.excluded.row)
      await page.getByTestId('comparison-cell-difference').getByText('Withheld', { exact: true }).waitFor()
      await page.getByText('Cell excluded in A or B.', { exact: true }).waitFor()
    }
    await capture('probe-' + name)
  }
  return result
}

async function checkRefusals(env, page, left, fixtures, capture) {
  const result = {}
  const unknown = await openComparison(page, left, fixtures.unknown)
  assert.equal(unknown.status(), 200)
  await probePicker(page).selectOption(probes.clear.id)
  result.unknown = {
    assumption: await checkMaskAssumption(page, left, fixtures.unknown, capture),
    applicability: await applicability(page, [clearProbe, { status: 'unverified', wording: /No exclusion mask/ }]),
    plot: await withheldPlot(page),
  }
  const difference = mapPane(page, 'comparison-difference-map')
  await difference.getByText(/No exclusion mask/).waitFor()
  assert.equal(await difference.locator('.studio-map').count(), 0)
  await capture('unverified-mask')

  await selectRuns(page, left, fixtures.partial)
  const skipped = []
  function noteCompare(request) {
    if (new URL(request.url()).pathname === '/api/v1/compare') skipped.push(request.url())
  }
  page.on('request', noteCompare)
  await button(page, 'Compare runs').click()
  const partial = page.locator('[data-testid="comparison-quality-b"][data-quality="partial"]')
  await partial.getByText('Partial results', { exact: true }).waitFor()
  const rejected = spawnSync(join(env.target, 'hydroflow'), [
    '--root', env.root, 'compare', left.id, fixtures.partial.id,
  ], { encoding: 'utf8' })
  assert.equal(rejected.status, 5)
  assert.match(rejected.stderr, /time axes differ/)
  await probePicker(page).selectOption(probes.clear.id)
  assert.ok(await timeline(page).isDisabled())
  assert.equal(await timeline(page).getAttribute('aria-valuetext'), '0 seconds, frame 1 of 1')
  await difference.getByText('Both runs must have complete results.', { exact: true }).waitFor()
  assert.equal(await difference.locator('.studio-map').count(), 0)
  assert.equal(await summary(page).count(), 0)
  result.partial = {
    applicability: await applicability(page, [clearProbe, clearProbe]),
    plot: await withheldPlot(page),
    cliExit: rejected.status,
    cliError: rejected.stderr.trim(),
    map: await difference.innerText(),
  }
  await capture('partial-results')
  page.off('request', noteCompare)
  assert.deepEqual(skipped, [])
  return result
}

function describe(fixture) {
  return {
    id: fixture.id, name: fixture.study.name, quality: fixture.quality, state: fixture.manifest.state,
    studySha256: fixture.manifest.resolved_study_sha256, frames: fixture.frame_count, period: fixture.period_s,
  }
}

async function compareRecentRuns(page, left, right, capture) {
  const recent = page.getByRole('list', { name: 'Recent saved runs', exact: true })
  const row = run => recent.locator(`[data-run-id="${run.id}"]`)
  const useA = button(row(left), 'Use as A')
  const useB = button(row(right), 'Use as B')
  const compare = button(page, 'Compare runs')
  const picker = side => page.getByLabel(`Run ${side}`, { exact: true })
  await row(left).getByText(left.study.name, { exact: true }).waitFor()
  await row(right).getByText(right.study.name, { exact: true }).waitFor()
  await row(left).getByText(left.id, { exact: true }).waitFor()
  await row(right).getByText('Completed', { exact: true }).waitFor()
  assert.ok(await recent.getByRole('listitem').count() <= 4)
  assert.ok(await compare.isDisabled())
  await capture('run-choice')

  const viewport = page.viewportSize()
  await page.setViewportSize({ width: 320, height: 844 })
  try {
    const buttons = await recent.getByRole('button').evaluateAll(elements => elements.map(element => {
      const { left, right, height } = element.getBoundingClientRect()
      return left >= 0 && right <= document.documentElement.clientWidth && height >= 44
    }))
    assert.ok(buttons.length && buttons.every(Boolean))
    assert.ok(await recent.locator('code').evaluateAll(ids => ids.every(id => id.scrollWidth <= id.clientWidth)))
  } finally {
    await page.setViewportSize(viewport)
  }

  await useA.press('Enter')
  assert.equal(await useA.getAttribute('aria-pressed'), 'true')
  assert.ok(await button(row(left), 'Use as B').isDisabled())
  assert.equal(await picker('A').inputValue(), left.id)
  assert.ok(await compare.isDisabled())
  await useB.click()
  assert.equal(await useB.getAttribute('aria-pressed'), 'true')
  assert.equal(await picker('B').inputValue(), right.id)
  assert.equal(await summary(page).count(), 0)

  const compared = postResponse(page, '/api/v1/compare')
  await compare.click()
  await recent.waitFor({ state: 'hidden' })
  const response = await compared
  assert.deepEqual(response.request().postDataJSON(), { left_run_id: left.id, right_run_id: right.id })
  return response
}

export async function replayComparison(env) {
  const { browser, base, checkCatalogue, evidence, revision } = env
  const page = await browser.newPage({
    viewport: { width: 1440, height: 960 }, deviceScaleFactor: 1, serviceWorkers: 'block', locale: 'en-GB',
  })
  const proof = { revision, chrome: browser.version(), renderer: 'canvas', screenshots: {}, blocked: [], errors: [] }
  async function guard(target) {
    target.setDefaultTimeout(12000)
    target.on('pageerror', error => proof.errors.push(error.message))
    await target.route('**/*', route => {
      const url = new URL(route.request().url())
      if (url.origin === base) return route.continue()
      proof.blocked.push(url.origin)
      return route.abort()
    })
  }
  async function screenshot(name, target = page) {
    const file = 'compare-' + name + '.png'
    const bytes = await target.screenshot({ path: join(evidence, file), fullPage: true, animations: 'disabled' })
    proof.screenshots[file] = { sha256: sha(bytes), route: new URL(target.url()).hash, viewport: target.viewportSize() }
  }
  async function capture(name, target = page) {
    checkCatalogue(await target.locator('main').getAttribute('data-catalogue'))
    for (const map of await target.locator('.studio-map').all()) {
      await map.and(target.locator('[data-painted="true"]')).waitFor()
    }
    await screenshot(name, target)
  }
  await guard(page)
  try {
    const fixtures = await makeComparisonFixtures(env)
    const { left, unknown, partial, original } = fixtures
    proof.fixtures = { left: describe(left), unknown: describe(unknown), partial: describe(partial) }
    const { right, copiedId, variantId } = await copyAndRun(env, page, capture, fixtures)
    proof.fixtures.right = describe(right)
    proof.copy = { originalStudyId: fixtures.saved.id, originalFileSha256: sha(original), copiedId, variantId }

    await page.getByRole('link', { name: 'Compare', exact: true }).click()
    const response = await compareRecentRuns(page, left, right, capture)
    for (const side of ['a', 'b']) {
      const completed = page.locator(`[data-testid="comparison-quality-${side}"][data-quality="complete"]`)
      await completed.getByText('Complete results', { exact: true }).waitFor()
    }
    proof.assumptions = await checkAssumptions(page, left, right, capture)
    proof.aggregate = await checkAggregate(env, page, response, left, right)
    proof.frames = await checkSharedFrames(page, left, right, capture)
    proof.applicability = await applicability(page, [clearProbe, clearProbe])
    proof.peakDifference = await checkPeakDifference(page, left, right, capture)
    proof.exclusions = await checkExclusions(page, left, capture)

    // Release B's run so it can be selected as A.
    await page.getByLabel('Run B', { exact: true }).selectOption('')
    const reversed = await openComparison(page, right, left)
    assert.equal(reversed.status(), 200)
    const { probe, peaks } = proof.peakDifference
    proof.peakDifference.reversed = await checkSignedPeakDifference(page, probe, [right, left], [peaks[1], peaks[0]])
    const reversedSummary = await checkAggregate(env, page, reversed, right, left)
    proof.summaryLayouts = await checkSummaryLayouts(page, reversedSummary.cli)
    // Release the original A run before the existing checks select it as A again.
    await page.getByLabel('Run B', { exact: true }).selectOption('')
    proof.refusals = await checkRefusals(env, page, left, fixtures, capture)
    proof.coverage = {}
    await checkAdditionalStates(env, { page, guard, capture }, left, right, proof.coverage)
    proof.exports = await checkExports(env, page, capture, right)
    proof.partialExport = await checkExports(env, page, capture, partial, { seriesOnly: true })
    assert.deepEqual(proof.errors, [])
    assert.deepEqual(proof.blocked, [])
    proof.passed = true
  } catch (error) {
    proof.passed = false
    proof.error = String(error)
    await screenshot('failure').catch(() => {})
    console.error(page.url(), await page.locator('body').innerText())
    throw error
  } finally {
    await writeFile(join(evidence, 'comparison.json'), JSON.stringify(proof, null, 2) + '\n')
    await page.close()
  }
}
