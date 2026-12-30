import assert from 'node:assert/strict'
import { chromium } from 'playwright'
import {
  archive, archivedField, button, launch, openComparison, postResponse, probes, selectRuns,
} from './compare-fixtures.mjs'
import { checkCompareLayouts } from './compare-layout.mjs'
import { mapPane, probePicker, timeline } from './compare-maps.mjs'
import { sha } from './read-export.mjs'

const paneIds = ['comparison-map-a', 'comparison-map-b', 'comparison-difference-map']
const summary = page => page.getByRole('region', { name: 'Numerical summary', exact: true })
const plot = page => page.getByTestId('comparison-probe-difference')

async function assertNoDifferences(page) {
  assert.equal(await page.getByTestId('comparison-summary').count(), 0)
  assert.equal(await page.locator('[data-testid="comparison-difference-map"][data-frame]').count(), 0)
  assert.equal(await plot(page).locator('.uplot, .chart-selected').count(), 0)
  assert.equal(await page.locator('[data-testid^="comparison-peak-"][data-value]').count(), 0)
  const delta = page.getByTestId('comparison-cell-difference')
  if (await delta.count()) assert.match(await delta.innerText(), /^(?:Withheld|Unavailable)$/)
}

async function newPair(page, left, right) {
  await page.reload({ waitUntil: 'domcontentloaded' })
  await selectRuns(page, left, right)
}

async function loadingAndRetry(env, page, left, right, capture) {
  await newPair(page, left, right)
  let resume
  const ready = new Promise(resolve => { resume = resolve })
  await page.route(env.base + '/api/v1/studio/runs/' + left.id, async route => {
    await ready
    await route.continue()
  }, { times: 1 })
  await page.route(env.base + '/api/v1/compare', route => route.abort('internetdisconnected'), { times: 1 })
  const waiting = page.getByText('Reading both run archives…', { exact: true })
  try {
    await button(page, 'Compare runs').click()
    await waiting.waitFor()
    await assertNoDifferences(page)
    await capture('loading-archives')
  } finally {
    resume()
  }

  const warning = summary(page).getByText(/Check that the local HydroFlow server is running/)
  await warning.waitFor()
  await plot(page).getByText(/Comparison withheld/).waitFor()
  await assertNoDifferences(page)
  const message = await warning.innerText()
  await capture('local-connection-error')

  const retryResponse = postResponse(page, '/api/v1/compare')
  await button(summary(page), 'Retry comparison').click()
  const response = await retryResponse
  assert.equal(response.status(), 200)
  await page.getByTestId('comparison-summary').waitFor()
  await mapPane(page, 'comparison-difference-map', 0).locator('.studio-map[data-painted="true"]').waitFor()
  await plot(page).locator('.chart-selected[data-frame="0"]').waitFor()
  await capture('local-connection-retried')
  return { loading: 'Delayed one real archive request', outage: 'Aborted one local comparison request', message, retried: 200 }
}

async function disjointRuns(env, source) {
  const fixtures = []
  for (const field of ['depth', 'velocity_east']) {
    const study = structuredClone(source)
    study.name = 'Saved only: ' + (field === 'depth' ? 'water depth' : 'eastward velocity')
    study.outputs.fields = study.outputs.fields.filter(output => output.name === field)
    const fixture = await launch(env, study, 'complete')
    assert.deepEqual(fixture.study.outputs.fields.map(output => output.name), [field])
    fixtures.push(fixture)
  }
  assert.equal(fixtures[0].period_s, fixtures[1].period_s)
  assert.equal(fixtures[0].frame_count, fixtures[1].frame_count)
  return fixtures
}

async function nonConvergedRun(env) {
  if (env.unconvergedId) return archive(env, env.unconvergedId, 'unconverged')
  const study = await (await env.local('/api/v1/studio/examples/lake-at-rest')).json()
  study.name = 'Lake at rest: accepted-step budget witness'
  study.conditions.duration_s = 1000000
  study.outputs.every_steps = study.conditions.duration_s
  return launch(env, study, 'unconverged')
}

async function refuseComparison(page, left, right, reason, name, capture) {
  await newPair(page, left, right)
  const calls = []
  const note = request => {
    if (new URL(request.url()).pathname === '/api/v1/compare') calls.push(request.url())
  }
  page.on('request', note)
  try {
    await button(page, 'Compare runs').click()
    const quality = page.locator(`[data-testid="comparison-quality-b"][data-quality="${right.quality}"]`)
    await quality.waitFor()
    const explanation = summary(page).getByText(reason, { exact: false })
    await explanation.waitFor()
    await plot(page).getByText(/Comparison withheld/).waitFor()
    await assertNoDifferences(page)
    await capture(name)
    assert.deepEqual(calls, [])
    return { runIds: [left.id, right.id], quality: await quality.innerText(), message: await explanation.innerText() }
  } finally {
    page.off('request', note)
  }
}

async function views(page, view, renderer, frame) {
  const maps = []
  for (const id of paneIds) {
    const map = mapPane(page, id, frame).locator(`.studio-map[data-view="${view}"][data-painted="true"]`)
    await map.locator(`[data-renderer="${renderer}"]`).waitFor()
    maps.push(map)
  }
  return maps
}

async function checkView(page, renderer, left, right, capture) {
  await views(page, 'plan', renderer, 0)
  await probePicker(page).selectOption(probes.clear.id)
  await timeline(page).press('ArrowRight')
  const frame = 1
  const plan = await views(page, 'plan', renderer, frame)
  const png = map => map.screenshot({
    style: '.studio-map-legend,.studio-map-view,.studio-map-north,.studio-basemap {visibility:hidden}',
  })
  const initialPaint = renderer === 'giro3d' ? (await Promise.all(plan.map(png))).map(sha) : null
  const cell = probes.clear.row * left.study.domain.grid.columns + probes.clear.column
  const fields = await Promise.all([left, right].map(run => archivedField(run, 'depth', frame)))
  const expected = fields[1].samples[cell] - fields[0].samples[cell]
  const sample = plot(page).locator(`.chart-selected[data-frame="${frame}"]`).getByText(`${expected} m`, { exact: true })
  await sample.waitFor()

  await button(page, 'Relief').click()
  const view = renderer === 'giro3d' ? 'relief' : 'plan'
  const rendered = await views(page, view, renderer, frame)
  const paint = initialPaint ? (await Promise.all(rendered.map(png))).map(sha) : null
  if (paint) {
    for (const [i, digest] of paint.entries()) assert.notEqual(digest, initialPaint[i])
  } else {
    for (const map of rendered) {
      await map.getByText('Relief unavailable. This device could not render the terrain. Showing Plan.').waitFor()
    }
  }
  await sample.waitFor()
  assert.equal(await timeline(page).inputValue(), String(frame))
  await capture('relief-' + renderer, page)
  await button(page, 'Plan').click()
  await views(page, 'plan', renderer, frame)
  return {
    requested: 'relief', rendered: view, renderer, frame, probeDifference: expected,
    ...(paint ? { planSha256: initialPaint, reliefSha256: paint } : {}),
  }
}

export async function checkAdditionalStates(env, { page, capture, guard }, left, right, proof) {
  const [depth, velocity] = await disjointRuns(env, left.study)
  proof.disjoint = await refuseComparison(page, depth, velocity,
    'The runs have no matching saved quantities.', 'disjoint-saved-quantities', capture)
  await page.getByText('The runs have no matching saved grid quantities.', { exact: true }).waitFor()
  proof.disjoint.savedOutputs = [depth, velocity].map(run => run.study.outputs.fields.map(field => field.name))
  const capped = await nonConvergedRun(env)
  assert.equal(capped.manifest.state, 'failed')
  assert.equal(capped.manifest.diagnostics.step_count, 100000)
  proof.unconverged = await refuseComparison(page, left, capped,
    'Both runs must have complete results.', 'unconverged-comparison', capture)
  proof.unconverged.steps = capped.manifest.diagnostics.step_count
  assert.match(proof.unconverged.quality, /Unconverged/)
  proof.connection = await loadingAndRetry(env, page, left, right, capture)
  proof.reliefFallback = await checkView(page, 'canvas', left, right, capture)

  const webgl = await chromium.launch({ channel: 'chrome', args: [
    '--disable-background-networking', '--enable-unsafe-swiftshader',
  ] })
  try {
    const relief = await webgl.newPage({
      viewport: { width: 1440, height: 960 }, deviceScaleFactor: 1, serviceWorkers: 'block', locale: 'en-GB',
    })
    await guard(relief)
    try {
      await relief.goto(env.base + '/#/compare', { waitUntil: 'domcontentloaded' })
      assert.equal((await openComparison(relief, left, right)).status(), 200)
      proof.relief = await checkView(relief, 'giro3d', left, right, capture)
    } catch (error) {
      await capture('relief-failure', relief).catch(() => {})
      throw error
    }
  } finally {
    await webgl.close()
  }
  proof.layout = await checkCompareLayouts(page, capture)
}
