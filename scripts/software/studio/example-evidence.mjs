import assert from 'node:assert/strict'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { performance } from 'node:perf_hooks'
import { chromium } from 'playwright'
import { checkWarnings } from './example-warnings.mjs'
import { button, postResponse } from './compare-fixtures.mjs'
import { exactish, runPath, sha } from './read-export.mjs'
import { painted, timeline } from './read-map.mjs'
import { checkBoundaryLabels } from './example-boundaries.mjs'
import { inspectComparisonPeak, inspectReadings } from './example-readings.mjs'

const [scenario, base, output, archiveRoot, gorgeStudy] = process.argv.slice(2)
const usage = 'Usage: node example-evidence.mjs <bridge|gorge> <base-url> <output> <run-root> [gorge.json]'
assert.ok((scenario === 'bridge' || scenario === 'gorge') && base && output && archiveRoot &&
  (scenario === 'bridge' || gorgeStudy), usage)
assert.match(base, /^http:\/\/127\.0\.0\.1:[1-9]\d{0,4}$/)
const bridge = scenario === 'bridge'
const probe = bridge ? 'Bridge' : 'Upper gorge'
const runTimeout = Number(process.env.HYDROFLOW_EXAMPLE_TIMEOUT_MS ?? 300000)
assert.ok(Number.isSafeInteger(runTimeout) && runTimeout > 0)

const studio = '/api/v1/studio'
const studyRoute = studio + '/studies'
const originalPath = bridge ? 'data/examples/bridge/study.json' : gorgeStudy
const bridgePins = {
  'study.json': 'd3d4120ae8f4cddbdf98b69f275de6455e67b74b2d1cea9c6fb134de3a53de91',
  'original-inflow.json': 'fe71f0575e7f44075e5bd802d6753778d56425097f235737b19f121d26766f9d',
  'reduced-inflow.json': '35029ae4049f43d96ea37af30039c0577ea2da6fa173cd4d41e3b147be5f2773',
}
const changed = bridge ? 'incoming_flow' : 'numerics.manning.default.n'
const variantName = bridge ? 'Reduced' : 'Reyran gorge, fictional release, higher roughness'
const proof = {
  scenario, probe, browser: null, renderer: 'canvas', passed: false, inputs: {}, runs: {},
  screenshots: {}, console: [], pageErrors: [], blockedRequests: [],
}
const now = () => performance.now()
const ms = start => Math.round(now() - start)
const jsonFile = async (file, value) => writeFile(join(output, file), JSON.stringify(value, null, 2) + '\n')

function westDischarge(study) {
  const segments = study.conditions.boundaries.filter(segment => segment.edge === 'west')
  assert.equal(segments.length, 1)
  return segments[0].condition.value.discharge
}

async function local(path, timeout = 30000) {
  assert.ok(path.startsWith('/') && !path.startsWith('//'))
  const response = await fetch(base + path, { redirect: 'error', signal: AbortSignal.timeout(timeout) })
  assert.ok(response.ok, path + ' returned HTTP ' + response.status)
  return response
}

async function input(path, expected) {
  const bytes = await readFile(path)
  const digest = sha(bytes)
  if (expected) assert.equal(digest, expected, 'Unexpected input SHA-256 for ' + path)
  proof.inputs[path] = { sha256: digest, bytes: bytes.length }
  return JSON.parse(bytes)
}

async function expectedStudies() {
  const original = await input(originalPath, bridge ? bridgePins['study.json'] : undefined)
  const variant = structuredClone(original)
  variant.name = variantName
  if (bridge) {
    const source = 'data/examples/bridge/'
    const originalFlow = await input(source + 'original-inflow.json', bridgePins['original-inflow.json'])
    const reducedFlow = await input(source + 'reduced-inflow.json', bridgePins['reduced-inflow.json'])
    assert.deepEqual(westDischarge(original).inflow_m2_s, originalFlow)
    westDischarge(variant).inflow_m2_s = reducedFlow
  } else {
    assert.equal(original.numerics.manning.default.n, 0.035)
    variant.numerics.manning.default.n = 0.045
  }
  return { original, variant }
}

async function openOriginal(page, original) {
  await page.goto(base, { waitUntil: 'domcontentloaded' })
  await page.getByRole('heading', { name: 'Hydraulic studies', exact: true }).waitFor()
  if (bridge) {
    await page.locator('a[href="#/example/bridge"]').click()
  } else {
    await page.getByTestId('reyran-study-file').setInputFiles(resolve(gorgeStudy))
  }
  await page.getByRole('heading', { name: original.name, exact: true }).waitFor()
  await painted(page, 'canvas')
  const id = new URL(page.url()).hash.split('/').at(-1)
  if (bridge) {
    assert.equal(id, 'bridge')
  } else {
    const saved = await (await local(studyRoute + '/' + id)).json()
    assert.deepEqual(saved.study, original)
  }
  return id
}

async function openCopy({ page, capture }, expected, originalName) {
  await button(page, 'Copy as variant').click()
  const dialog = page.getByRole('dialog', { name: 'Copy as variant', exact: true })
  await dialog.getByRole('textbox', { name: 'Variant name' }).fill(expected.name)
  const choice = dialog.getByTestId(bridge ? 'variant-reduced-inflow' : 'variant-reyran-roughness')
  await choice.check()
  await capture('copy-option', choice)
  const copied = postResponse(page, studyRoute + '/variant')
  await button(dialog, 'Create variant').click()
  const response = await copied
  assert.equal(response.status(), 200)
  assert.deepEqual(response.request().postDataJSON(), { study: { ...expected, name: originalName }, name: expected.name })
  const saved = await response.json()
  assert.deepEqual(saved.study, expected)
  await page.getByRole('heading', { name: expected.name, exact: true }).waitFor()
  await painted(page, 'canvas')
  assert.equal(new URL(page.url()).hash, '#/study/' + saved.id)
  return saved.id
}

async function inspectAssumptions({ page, capture }, expected, label) {
  const tree = page.getByRole('complementary', { name: 'Study tree' })
  const bed = page.getByRole('region', { name: 'Riverbed declaration', exact: true })
  const sourceHeading = bed.getByRole('heading', { name: 'Bed elevation source', exact: true })
  await sourceHeading.waitFor()
  const visible = await sourceHeading.evaluate(element => new Promise(resolve => {
    const observer = new IntersectionObserver(([entry]) => {
      observer.disconnect()
      resolve(entry.intersectionRatio === 1)
    })
    observer.observe(element)
  }))
  assert.ok(visible, 'The bed source heading is visible on opening the study')
  await bed.getByText('Assumed bed', { exact: true }).waitFor()
  await bed.getByText(expected.domain.terrain_metadata.bed.description, { exact: true }).waitFor()
  const terrain = button(tree, 'Terrain & bed')
  await terrain.click()
  assert.equal(await terrain.getAttribute('aria-current'), 'true')
  if (bridge) {
    await bed.getByText('No raster provenance is recorded for this study.', { exact: true }).waitFor()
  }
  await button(tree, 'Flow conditions').click()
  const conditions = page.getByRole('region', { name: 'Flow conditions', exact: true })
  const boundaries = conditions.getByRole('list', { name: 'Boundary conditions', exact: true })
  await boundaries.waitFor()
  await checkBoundaryLabels(boundaries, expected.conditions.boundaries)
  const example = page.getByTestId(bridge ? 'bridge-inflow' : 'reyran-assumptions').first()
  await example.waitFor()
  const heading = bridge ? (expected.name === variantName ? 'Reduced incoming flow' : 'Original incoming flow')
    : 'Fictional Reyran gorge exercise'
  await example.getByRole('heading', { name: heading, exact: true }).waitFor()
  await example.locator('summary').click()
  if (bridge) {
    const table = example.getByRole('table', { name: 'West boundary input series', exact: true })
    const samples = westDischarge(expected).inflow_m2_s.series.samples
    const cells = await table.locator('tbody td').allInnerTexts()
    assert.deepEqual(cells.map(cell => Number(cell.replaceAll(',', ''))),
      samples.flatMap(sample => [sample.time_s, sample.value]))
  } else {
    const list = example.getByRole('list', { name: 'Boundary assumptions', exact: true })
    assert.equal(await list.getByRole('listitem').count(), expected.conditions.boundaries.length)
    assert.match(await example.innerText(), new RegExp('Default Manning n ' + expected.numerics.manning.default.n))
  }
  await capture(label + '-assumptions', example.locator('summary'))
  await capture(label + '-boundaries', boundaries)
  const details = { bed: await bed.innerText(), boundaries: await boundaries.innerText(), disclosed: await example.innerText() }
  await example.locator('summary').click()
  return details
}

async function runStudy(context, expected, label, setupStart) {
  const { page, capture } = context
  const recorded = proof.runs[label] = { studyName: expected.name, timings: {} }
  recorded.assumptions = await inspectAssumptions(context, expected, label + '-input')
  await button(page, 'Prepare study').click()
  await button(page, 'Check & run').click()
  await page.getByTestId(bridge ? 'bridge-inflow' : 'reyran-assumptions').first().waitFor()
  const validated = postResponse(page, studio + '/validate')
  const estimated = postResponse(page, studio + '/estimate')
  await button(page, 'Validate and estimate').click()
  const [validation, estimate] = await Promise.all([validated, estimated])
  assert.equal(validation.status(), 200)
  assert.equal(estimate.status(), 200)
  const studyBytes = estimate.request().postDataBuffer()
  assert.ok(studyBytes)
  assert.deepEqual(validation.request().postDataBuffer(), studyBytes)
  assert.deepEqual(JSON.parse(studyBytes), expected)
  recorded.estimate = await estimate.json()
  const digest = recorded.studySha256 = recorded.estimate.resolved_study_sha256
  assert.match(digest, /^[a-f0-9]{64}$/)
  assert.equal((await validation.json()).resolved_study_sha256, digest)
  assert.equal(recorded.estimate.cells, expected.domain.grid.columns * expected.domain.grid.rows)
  const panel = page.getByTestId('run-estimate')
  await panel.waitFor()
  await page.getByText(digest, { exact: true }).waitFor()
  for (const text of ['Time steps', 'Wall-clock runtime', 'Peak worker memory', 'Field storage', 'Stored frames']) {
    await panel.getByText(text, { exact: true }).waitFor()
  }
  recorded.timings.setup = ms(setupStart)
  recorded.estimateDisplayed = await panel.innerText()
  recorded.studyFile = label + '.study.json'
  recorded.studyFileSha256 = sha(studyBytes)
  await writeFile(join(output, recorded.studyFile), studyBytes)
  await capture(label + '-estimate', panel.getByText('Wall-clock runtime', { exact: true }))

  const launched = postResponse(page, studio + '/launch')
  const launchStart = now()
  await button(page, 'Start local run').click()
  const launch = await launched
  assert.equal(launch.status(), 202)
  assert.equal(launch.request().headers()['x-hydroflow-study-sha256'], digest)
  assert.deepEqual(launch.request().postDataBuffer(), studyBytes)
  const receipt = await launch.json()
  assert.equal(receipt.resolved_study_sha256, digest)
  const id = recorded.id = receipt.run_id
  assert.ok(/^[A-Za-z0-9_-]+$/.test(id), 'Unexpected run ID')
  const events = await (await local('/api/v1/runs/' + id + '/events', runTimeout)).text()
  recorded.timings.launchToArchive = ms(launchStart)
  recorded.eventsFile = label + '.events.txt'
  await writeFile(join(output, recorded.eventsFile), events)
  const state = events.match(/^event: state\r?\ndata: (.+)$/m)
  assert.ok(state, 'No terminal event')
  assert.deepEqual(JSON.parse(state[1]), { state: 'completed', quality: 'complete' })
  await page.locator('[data-testid="run-monitor"][data-state="completed"][data-quality="complete"]')
    .waitFor({ timeout: runTimeout })
  recorded.timings.launchToMonitor = ms(launchStart)
  const archive = await (await local(runPath(id))).json()
  const { manifest } = archive
  const archivePath = join(archiveRoot, id)
  const archivedManifest = await readFile(join(archivePath, 'manifest.json'))
  const archivedStudy = await readFile(join(archivePath, 'study.resolved.json'))
  assert.deepEqual(JSON.parse(archivedManifest), manifest)
  assert.deepEqual(JSON.parse(archivedStudy), expected)
  assert.deepEqual(archive.study, expected)
  assert.equal(sha(archivedStudy), digest)
  assert.equal(manifest.run_id, id)
  assert.equal(manifest.state, 'completed')
  assert.equal(archive.quality, 'complete')
  assert.equal(archive.frame_count, recorded.estimate.frames)
  assert.equal(manifest.diagnostics.elapsed_s, expected.conditions.duration_s)
  recorded.actual = {
    cells: recorded.estimate.cells, frames: archive.frame_count, steps: manifest.diagnostics.step_count,
    outputBytes: archivedManifest.length + manifest.artefacts.reduce((total, entry) => total + entry.size_bytes, 0),
    fieldBytes: manifest.artefacts.reduce((total, entry) => total + (entry.kind === 'field' ? entry.size_bytes : 0), 0),
    threads: manifest.resources.cpu_threads, manifestSha256: sha(archivedManifest), timestamps: manifest.timestamps,
  }

  await capture(label + '-completed', page.getByTestId('run-results'))
  const { display, verification, ...readings } = await inspectReadings(context, label, archive, probe, archiveRoot)
  Object.assign(recorded, readings)
  Object.assign(recorded.timings, { display, verification })
  recorded.resultAssumptions = await inspectAssumptions(context, archive.study, label + '-result')
  recorded.qualityFile = await inspectQuality(context, archive, label)
}

async function inspectQuality({ page, capture }, archive, label) {
  const tree = page.getByRole('complementary', { name: 'Study tree' })
  const { manifest } = archive
  await button(tree, 'Diagnostics').click()
  const diagnostics = page.getByRole('region', { name: 'Diagnostics', exact: true })
  await diagnostics.getByText('Volume residual', { exact: true }).waitFor()
  await capture(label + '-diagnostics', diagnostics)
  const shown = diagnostics.getByRole('list', { name: 'Run warning messages' })
  checkWarnings(manifest.warnings, await shown.getByRole('listitem').allInnerTexts())
  const rawWarnings = diagnostics.getByText('Raw warning messages', { exact: true })
  if (await rawWarnings.count()) await rawWarnings.click()
  const report = {
    runId: manifest.run_id, state: manifest.state, quality: archive.quality, diagnostics: manifest.diagnostics,
    warnings: manifest.warnings, terrainMetadata: manifest.terrain_metadata, displayed: await diagnostics.innerText(),
    checkedValues: {},
  }
  const { elapsed_s: elapsed, step_count: steps, residual_m3: residual, backflow_m3: backflow,
    min_depth_m: minimumDepth } = manifest.diagnostics
  for (const [label, expected, unit] of [
    ['Recorded warnings', manifest.warnings.length, ''], ['Simulated time', elapsed, ' s'],
    ['Time steps', steps, ''], ['Volume residual', residual, ' m³'], ['Backflow through free outlets', backflow, ' m³'],
    ['Minimum depth', minimumDepth, ' m'],
  ]) {
    const row = diagnostics.locator('dl.facts > div').filter({ has: page.getByText(label, { exact: true }) })
    const displayed = await row.locator('dd').innerText()
    assert.ok(displayed.endsWith(unit), label + ' has an unexpected unit')
    const value = Number(displayed.slice(0, displayed.length - unit.length).replaceAll(',', '').replaceAll('−', '-'))
    if (Number.isInteger(expected)) assert.equal(value, expected, label)
    else exactish(value, expected, label, 5e-6)
    report.checkedValues[label] = { expected, displayed }
  }
  for (const warning of manifest.warnings) assert.ok(report.displayed.includes(warning))
  if (label === 'original') {
    await button(tree, 'Terrain & bed').click()
    const sources = page.getByRole('region', { name: 'Source provenance', exact: true })
    const provenance = manifest.terrain_metadata?.provenance
    if (provenance?.length) {
      await sources.locator('summary').first().click()
      const hash = sources.getByText(provenance[0].input_sha256, { exact: true }).first()
      await capture('original-provenance', hash)
      report.provenanceDisplayed = await sources.innerText()
    }
    for (const title of ['Model limits', 'Validation report']) {
      await button(page, title).click()
      const dialog = page.getByRole('dialog', { name: title, exact: true })
      const source = dialog.locator('.doc-source')
      await source.waitFor()
      await capture(title.toLowerCase().replace(' ', '-'), source)
      report[title] = await source.innerText()
      await page.keyboard.press('Escape')
      await dialog.waitFor({ state: 'hidden' })
    }
  }
  const file = label + '.quality.json'
  await jsonFile(file, report)
  return file
}

async function compare({ page, capture }, expected) {
  const left = proof.runs.original
  const right = proof.runs.variant
  const start = now()
  await page.getByRole('link', { name: 'Compare run', exact: true }).click()
  await page.getByLabel('Run A', { exact: true }).selectOption(left.id)
  await page.getByLabel('Run B', { exact: true }).selectOption(right.id)
  const compared = postResponse(page, '/api/v1/compare')
  await button(page, 'Compare runs').click()
  const response = await compared
  assert.equal(response.status(), 200)
  assert.deepEqual(response.request().postDataJSON(), { left_run_id: left.id, right_run_id: right.id })
  const summary = page.getByTestId('comparison-summary')
  await summary.waitFor()
  const { comparison: aggregate } = await response.json()
  assert.equal(aggregate.frame_count, left.actual.frames)
  assert.equal(aggregate.frame_count, right.actual.frames)
  for (const field of aggregate.variables) {
    const row = summary.locator(`[data-field="${field.name}"]`)
    const values = [field.sample_count, field.max_absolute_difference, field.mean_absolute_difference, field.signed_bias]
    assert.deepEqual(await row.locator('td').allInnerTexts(), values.map(String))
  }
  assert.ok(aggregate.variables.find(field => field.name === 'depth').max_absolute_difference > 0)
  const assumptions = page.getByTestId('assumption-differences')
  const changes = assumptions.locator('tr[data-setting]')
  await changes.first().waitFor()
  assert.equal(await changes.count(), 1)
  const setting = await changes.first().getAttribute('data-setting')
  if (bridge) {
    assert.match(setting, /^conditions\.boundaries\.west\..*\.inflow_m2_s\.series\.samples$/)
    const a = westDischarge(expected.original).inflow_m2_s.series.samples
    const b = westDischarge(expected.variant).inflow_m2_s.series.samples
    const different = a.flatMap((sample, i) => sample.value === b[i].value && sample.time_s === b[i].time_s ? [] : [i])
    const entries = assumptions.getByTestId('assumption-change-list')
    assert.equal(await entries.locator('tbody tr').count(), different.length)
    for (const index of different) {
      const row = entries.locator(`[data-entry="${index}"]`)
      assert.deepEqual(await row.locator('td').allInnerTexts(),
        [a[index], b[index]].map(sample => `${sample.value} m²/s at ${sample.time_s} s`))
    }
  } else {
    assert.equal(setting, changed)
    assert.deepEqual(await changes.first().locator('td').allInnerTexts(), ['0.035 s/m⅓', '0.045 s/m⅓'])
  }
  const picker = page.getByRole('combobox', { name: 'Probe', exact: true })
  await picker.selectOption(probe)
  const delta = page.getByTestId('comparison-peak-depth-difference')
  await delta.waitFor()
  const expectedDelta = right.reading.depth - left.reading.depth
  exactish(Number(await delta.getAttribute('data-value')), expectedDelta, 'B minus A peak depth')
  const displayedPeaks = {}
  for (const [side, run] of [['a', left], ['b', right]]) {
    const reading = page.locator(`[data-side="${side}"]`)
    const { depth, elapsed } = run.reading
    displayedPeaks[side] = await inspectComparisonPeak(reading, depth, elapsed)
  }
  if (bridge) {
    assert.notEqual(left.reading.depth.toFixed(2), right.reading.depth.toFixed(2),
      'The two supplied inflows must give distinguishable saved probe depths at the displayed precision')
  }
  const order = expectedDelta > 0 ? 'b' : expectedDelta < 0 ? 'a' : 'equal'
  const outcome = page.getByTestId('comparison-depth-order')
  await outcome.waitFor()
  assert.equal(await outcome.getAttribute('data-order'), order)
  const higherPeakStudy = order === 'equal' ? null : (order === 'a' ? left : right).studyName
  const depthOrder = { order, higherPeakStudy, displayed: (await outcome.innerText()).replace(/\s+/g, ' ').trim() }
  if (higherPeakStudy) assert.ok(depthOrder.displayed.includes(higherPeakStudy))
  const frame = left.actual.frames - 1
  await timeline(page).press('End')
  assert.equal(await timeline(page).inputValue(), String(frame))
  const chart = page.getByTestId('comparison-probe-difference').locator(`.chart-selected[data-frame="${frame}"]`)
  await chart.waitFor()
  const chartReading = await chart.locator('.chart-readings dd').innerText()
  assert.ok(chartReading.endsWith(' m'))
  const lastDepthDifference = right.reading.samples[frame] - left.reading.samples[frame]
  exactish(Number(chartReading.slice(0, -2).replaceAll(',', '').replaceAll('−', '-')),
    lastDepthDifference, 'Difference at the last saved sample', 5e-6)
  const mapIds = ['comparison-map-a', 'comparison-map-b', 'comparison-difference-map']
  const maps = mapIds.map(id =>
    page.getByTestId(id).and(page.locator(`[data-frame="${frame}"]`)).locator('.studio-map[data-painted="true"]'))
  await Promise.all(maps.map(map => map.waitFor()))
  const comparison = ms(start)
  await capture('comparison-maps', maps[0])
  await capture('comparison-assumptions', changes.first())
  await capture('comparison-probe', delta)
  await capture('comparison-summary', summary)
  for (const [side, run] of [['A', left], ['B', right]]) {
    const card = page.getByRole('region', { name: `Run ${side} warnings`, exact: true })
    const record = JSON.parse(await readFile(join(archiveRoot, run.id, 'manifest.json')))
    const alerts = record.warnings
    await card.getByText(`${alerts.length} recorded ${alerts.length === 1 ? 'warning' : 'warnings'}`,
      { exact: true }).waitFor()
    checkWarnings(alerts, await card.getByRole('listitem').allInnerTexts())
    const details = card.getByRole('link', { name: `Open run ${side} diagnostics`, exact: true })
    if (alerts.length) {
      assert.equal(await details.getAttribute('href'), `#/run/${run.id}?view=diagnostics`)
      if (record.diagnostics.backflow_m3 > 0) {
        assert.match(await card.innerText(), /Water entered through a free outlet/)
      }
    } else assert.equal(await details.count(), 0)
    await capture('comparison-warnings-' + side, card)
  }
  return {
    timing: comparison, changed, setting, aggregate, assumptions: await assumptions.innerText(),
    peakDepthDifference: expectedDelta, displayed: await delta.innerText(), depthOrder, displayedPeaks,
    lastSample: { frame, depthDifference: lastDepthDifference, displayed: chartReading },
  }
}

await mkdir(output, { recursive: true })
let browser
let page
try {
  const expected = await expectedStudies()
  const launchStart = now()
  browser = await chromium.launch({ channel: 'chrome', headless: true, args: [
    '--disable-background-networking', '--disable-webgl',
    '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
  ] })
  proof.browser = { version: browser.version(), launchMs: ms(launchStart), headless: true }
  page = await browser.newPage({
    viewport: { width: 1440, height: 980 }, serviceWorkers: 'block', locale: 'en-GB', acceptDownloads: true,
  })
  page.setDefaultTimeout(30000)
  page.on('console', message => proof.console.push({ type: message.type(), text: message.text() }))
  page.on('pageerror', error => proof.pageErrors.push(error.message))
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin === base) return route.continue()
    proof.blockedRequests.push(url.origin + url.pathname)
    return route.abort('internetdisconnected')
  })
  await page.routeWebSocket('**/*', socket => {
    const url = new URL(socket.url())
    if ('http://' + url.host === base && url.protocol === 'ws:') return socket.connectToServer()
    proof.blockedRequests.push(url.origin + url.pathname)
    return socket.close()
  })
  async function capture(name, witness) {
    if (witness) {
      await witness.scrollIntoViewIfNeeded()
      assert.ok(await witness.isVisible(), 'Screenshot witness outside the rendered page: ' + name)
    }
    const file = name + '.png'
    const bytes = await page.screenshot({ path: join(output, file), fullPage: true, animations: 'disabled' })
    proof.screenshots[name] = { file, sha256: sha(bytes), route: new URL(page.url()).hash }
  }
  const context = { page, base, output, capture }
  const setupStart = now()
  const originalId = await openOriginal(page, expected.original)
  await runStudy(context, expected.original, 'original', setupStart)
  const copyStart = now()
  const copiedId = await openCopy(context, expected.variant, expected.original.name)
  assert.notEqual(copiedId, originalId)
  proof.studyIds = { original: originalId, variant: copiedId }
  await runStudy(context, expected.variant, 'variant', copyStart)
  assert.equal(proof.runs.variant.studySha256, copiedId)
  proof.comparison = await compare(context, expected)
  const originalArchive = join(archiveRoot, proof.runs.original.id)
  assert.equal(sha(await readFile(join(originalArchive, 'manifest.json'))), proof.runs.original.actual.manifestSha256)
  assert.equal(sha(await readFile(join(originalArchive, 'study.resolved.json'))), proof.runs.original.studySha256)
  if (!bridge) {
    const originalSaved = await (await local(studyRoute + '/' + originalId)).json()
    assert.deepEqual(originalSaved.study, expected.original)
    assert.equal(proof.runs.original.studySha256, originalId)
  }
  const copySaved = await (await local(studyRoute + '/' + copiedId)).json()
  assert.deepEqual(copySaved.study, expected.variant)
  for (const [path, details] of Object.entries(proof.inputs)) {
    assert.equal(sha(await readFile(path)), details.sha256, 'Input changed during browser journey: ' + path)
  }
  assert.deepEqual(proof.pageErrors, [])
  assert.deepEqual(proof.console.filter(entry => entry.type === 'error'), [])
  assert.deepEqual(proof.blockedRequests, [])
  proof.totalJourneyMs = ms(setupStart)
  proof.passed = true
} catch (error) {
  proof.error = String(error)
  if (page) {
    proof.failureRoute = new URL(page.url()).hash
    proof.failureVisibleText = await page.locator('main').innerText({ timeout: 2000 }).catch(() => undefined)
    await page.screenshot({ path: join(output, 'failure.png'), fullPage: true, timeout: 4000 }).catch(() => {})
  }
  throw error
} finally {
  await jsonFile('browser.json', proof)
  await browser?.close()
}
