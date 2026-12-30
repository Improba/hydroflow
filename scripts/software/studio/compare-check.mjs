import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import {
  archivedField, button, cli, copyAndRun, makeComparisonFixtures, postResponse, probes,
} from './compare-fixtures.mjs'
import { checkExports } from './compare-exports.mjs'
import { checkSharedFrames, clickMapCell, mapPane, probePanel, probePicker, timeline } from './compare-maps.mjs'
import { sha } from './read-export.mjs'

const diffPlot = page => page.getByTestId('comparison-probe-difference')
const summary = page => page.getByTestId('comparison-summary')
const peakDifference = page => page.getByTestId('comparison-peak-depth-difference')

async function selectRuns(page, left, right) {
  await page.getByLabel('Run A', { exact: true }).selectOption(left.id)
  await page.getByLabel('Run B', { exact: true }).selectOption(right.id)
}

async function openComparison(page, left, right) {
  await selectRuns(page, left, right)
  const compared = postResponse(page, '/api/v1/compare')
  await button(page, 'Compare runs').click()
  const response = await compared
  assert.deepEqual(response.request().postDataJSON(), { left_run_id: left.id, right_run_id: right.id })
  return response
}

async function checkAssumptions(page, left, right) {
  const table = page.getByTestId('assumption-differences')
  const rows = table.locator('tbody tr')
  await rows.first().waitFor()
  assert.equal(await rows.count(), 1)
  assert.equal(await rows.first().getAttribute('data-setting'), 'conditions.initial.depth_m')
  const a = left.study.conditions.initial.depth_m
  const b = right.study.conditions.initial.depth_m
  const first = a.findIndex((value, i) => value !== b[i])
  assert.ok(first >= 0)
  const expected = [
    'Initial water depth (m)',
    `${a.length} entries · Entry ${first + 1} is ${a[first]}`,
    `${b.length} entries · Entry ${first + 1} is ${b[first]}`,
  ]
  assert.deepEqual(await rows.first().locator('th, td').allInnerTexts(), expected)
  return expected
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

  await probePicker(page).selectOption(id)
  const output = peakDifference(page)
  await output.waitFor()
  const shown = await output.innerText()
  assert.equal(shown, `${new Intl.NumberFormat('en-GB', { maximumSignificantDigits: 9 }).format(delta)} m`)
  assert.equal(await output.getAttribute('aria-label'), `Saved peak depth difference, B minus A: ${delta} m`)
  assert.equal(await output.getAttribute('data-value'), String(delta))
  const depthPeak = page.locator('.comparison-peak-delta').filter({ has: output })
  await depthPeak.getByText('Lower in B', { exact: true }).waitFor()
  for (const [i, side] of ['a', 'b'].entries()) {
    const recorded = page.locator(`[data-side="${side}"]`).getByTestId('comparison-recorded-peak-depth')
    const { value, elapsed } = peaks[i]
    assert.equal(await recorded.innerText(), `${value} m at ${elapsed} s`)
  }
  await timeline(page).press('End')
  await diffPlot(page).locator(`.chart-selected[data-frame="${left.frame_count - 1}"]`).waitFor()
  assert.equal(await output.innerText(), shown)
  await capture('saved-peak-difference')
  await timeline(page).press('Home')
  return {
    probe: id, samples, peaks, delta, simultaneous, shown,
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
  result.unknown = { applicability: await applicability(page, [
    clearProbe, { status: 'unverified', wording: /No exclusion mask/ },
  ]), plot: await withheldPlot(page) }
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

export async function replayComparison(env) {
  const { browser, base, checkCatalogue, evidence, revision } = env
  const page = await browser.newPage({
    viewport: { width: 1440, height: 960 }, deviceScaleFactor: 1, serviceWorkers: 'block', locale: 'en-GB',
  })
  page.setDefaultTimeout(12000)
  const proof = { revision, chrome: browser.version(), renderer: 'canvas', screenshots: {}, blocked: [], errors: [] }
  page.on('pageerror', error => proof.errors.push(error.message))
  await page.route('**/*', route => {
    const target = new URL(route.request().url())
    if (target.origin === base) return route.continue()
    proof.blocked.push(target.origin)
    return route.abort()
  })
  async function screenshot(name) {
    const file = 'compare-' + name + '.png'
    const bytes = await page.screenshot({ path: join(evidence, file), fullPage: true, animations: 'disabled' })
    proof.screenshots[file] = { sha256: sha(bytes), route: new URL(page.url()).hash }
  }
  async function capture(name) {
    checkCatalogue(await page.locator('main').getAttribute('data-catalogue'))
    // A copy or export dialog can obscure the map, but the background must still be ready.
    for (const map of await page.locator('.studio-map').all()) {
      await map.and(page.locator('[data-painted="true"]')).waitFor()
    }
    await screenshot(name)
  }
  try {
    const fixtures = await makeComparisonFixtures(env)
    const { left, unknown, partial, original } = fixtures
    proof.fixtures = { left: describe(left), unknown: describe(unknown), partial: describe(partial) }
    const { right, copiedId, variantId } = await copyAndRun(env, page, capture, fixtures)
    proof.fixtures.right = describe(right)
    proof.copy = { originalStudyId: fixtures.saved.id, originalFileSha256: sha(original), copiedId, variantId }

    await page.getByRole('link', { name: 'Compare', exact: true }).click()
    await page.getByLabel('Run A', { exact: true }).waitFor()
    await capture('run-choice')
    const response = await openComparison(page, left, right)
    for (const side of ['a', 'b']) {
      const completed = page.locator(`[data-testid="comparison-quality-${side}"][data-quality="complete"]`)
      await completed.getByText('Complete results', { exact: true }).waitFor()
    }
    proof.assumptions = await checkAssumptions(page, left, right)
    proof.aggregate = await checkAggregate(env, page, response, left, right)
    proof.frames = await checkSharedFrames(page, left, right, capture)
    proof.applicability = await applicability(page, [clearProbe, clearProbe])
    proof.peakDifference = await checkPeakDifference(page, left, right, capture)
    proof.exclusions = await checkExclusions(page, left, capture)
    proof.refusals = await checkRefusals(env, page, left, fixtures, capture)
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
