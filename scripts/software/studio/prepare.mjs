import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { join } from 'node:path'
import { elevation, checkExistingGrid, importTerrain, raster } from './prepare-terrain.mjs'
import { runPreparation } from './prepare-runs.mjs'

const crop = { row: 3, column: 4, columns: 24, rows: 18 }
const preparedName = 'Browser preparation exercise'
export const cells = crop.columns * crop.rows
export const initialDepth = 1.25
export const roughness = { n: 0.031, source: 'Synthetic roughness for the browser exercise' }

function sha(bytes) {
  return createHash('sha256').update(bytes).digest('hex')
}

function point(row, column) {
  return {
    easting_m: raster.west + (column + 0.5) * raster.cell,
    northing_m: raster.north - (row + 0.5) * raster.cell,
  }
}

async function checkEmptyStudy({ page, button, capture }) {
  await button('Start from terrain').click()
  const map = page.getByRole('region', { name: 'Empty terrain map', exact: true })
  await map.getByRole('heading', { name: 'No terrain yet', exact: true }).waitFor()
  const editor = page.getByRole('region', { name: 'Add terrain', exact: true })
  await editor.getByText('Import local terrain', { exact: true }).waitFor()
  await editor.getByText('Get IGN terrain', { exact: true }).waitFor()
  assert.equal(await page.locator('.studio-map').count(), 0)
  const steps = page.getByRole('navigation', { name: 'Preparation steps' })
  for (const step of ['Domain & probes', 'Flow conditions', 'Run settings', 'Check & run']) {
    assert.ok(await steps.getByRole('button', { name: step, exact: true }).isDisabled(), step + ' requires terrain')
  }
  assert.ok(await button('Save as new study').isDisabled())
  assert.equal(await button('Start local run').count(), 0)
  await capture('study-without-terrain', map)
  await button('Back to studies').click()
  await page.getByRole('heading', { name: 'Hydraulic studies', exact: true }).waitFor()
}

async function drawGeometry({ page, button, capture, checkDefaults }) {
  await button('Domain & probes').click()
  const map = page.locator('.studio-map[data-painted="true"] [data-renderer="canvas"]')
  const selected = page.getByTestId('geometry-selected-cell')
  async function pick(grid, row, column) {
    await map.waitFor()
    const { width, height } = await map.boundingBox()
    const cell = 0.88 * Math.min(width / grid.columns, height / grid.rows)
    await map.click({ position: {
      x: width / 2 + (column + 0.5 - grid.columns / 2) * cell,
      y: height / 2 + (row + 0.5 - grid.rows / 2) * cell,
    } })
    await selected.getByText(`Row ${row + 1}, column ${column + 1}`, { exact: true }).waitFor()
  }
  await pick(raster, crop.row, crop.column)
  await button('Use selection as first corner').click()
  await pick(raster, crop.row + crop.rows - 1, crop.column + crop.columns - 1)
  await button('Use selection as opposite corner').click()
  await capture('domain-selection', button('Apply crop'))
  await button('Apply crop').click()

  await button('Add probe').click()
  await page.getByLabel('Probe name', { exact: true }).fill('Gauge_1')
  await pick(crop, 6, 8)
  await button('Use selected cell for probe').click()
  await button('Save probe').click()
  await button('Add section').click()
  await page.getByLabel('Section name', { exact: true }).fill('Section_1')
  await pick(crop, 3, 4)
  await button('Use selected cell for start').click()
  await pick(crop, 12, 20)
  await button('Use selected cell for end').click()
  await button('Save section').click()
  await capture('probe-and-section', page.getByText('Section_1', { exact: true }))
  await button('Edit probe Gauge_1').click()
  await checkDefaults('probe-edit', ['Probe name', 'Probe easting (m)', 'Probe northing (m)'])
  await button('Cancel').click()
}

function assertDomain(domain, metadata) {
  const { grid } = domain
  assert.deepEqual([grid.columns, grid.rows], [crop.columns, crop.rows])
  assert.deepEqual([grid.origin_easting_m, grid.origin_northing_m, grid.origin_corner], [
    raster.west + crop.column * raster.cell, raster.north - crop.row * raster.cell, 'north_west',
  ])
  assert.equal(grid.cell_width_m, raster.cell)
  assert.equal(grid.cell_height_m, raster.cell)
  assert.deepEqual(domain.terrain, {
    kind: 'grid',
    elevation_m: Array.from({ length: cells }, (_, i) =>
      elevation(crop.row + Math.floor(i / crop.columns), crop.column + i % crop.columns)),
  })
  assert.deepEqual(domain.terrain_metadata, {
    bed: metadata.bed,
    provenance: metadata.provenance.map(source => ({
      ...source, transformations: [...source.transformations, 'clip_to_extent'],
    })),
  })
  assert.deepEqual(domain.probes, [{ id: 'Gauge_1', point: point(crop.row + 6, crop.column + 8) }])
  assert.deepEqual(domain.sections, [{
    id: 'Section_1', start: point(crop.row + 3, crop.column + 4), end: point(crop.row + 12, crop.column + 20),
  }])
}

async function setConditions({ page, button, capture, checkDefaults }) {
  await button('Flow conditions').click()
  await page.getByText('Initial discharge', { exact: true }).click()
  await page.locator('#conditions-edge-east').click()
  await checkDefaults('inherited-conditions')
  await page.locator('#conditions-depth-mode').selectOption('uniform')
  await page.locator('#conditions-depth-value').fill(String(initialDepth))
  await button('Apply initial water').click()
  await page.locator('#conditions-east-type').selectOption('outflow')
  await button('Apply boundary').click()
  await page.locator('#conditions-friction-mode').selectOption('uniform')
  await page.locator('#conditions-manning-n').fill(String(roughness.n))
  await page.locator('#conditions-manning-source').fill(roughness.source)
  await button('Apply roughness').click()
  await checkDefaults('conditions')
  await capture('water-boundary-roughness', page.locator('#conditions-manning-n'))
}

function assertConditions(study) {
  const { conditions, numerics } = study
  assert.deepEqual(conditions.initial, {
    depth_m: Array(cells).fill(initialDepth), qx_m2_s: Array(cells).fill(0), qy_m2_s: Array(cells).fill(0),
  })
  assert.deepEqual(numerics.manning.default, roughness)
  assert.deepEqual(numerics.manning.zones, [])
  assert.deepEqual(numerics.manning.zone_ids, [])
  const { condition, start_index, end_index_exclusive } = conditions.boundaries.find(side => side.edge === 'east')
  assert.deepEqual(condition, { kind: 'hydraulic', value: 'outflow' })
  assert.deepEqual([start_index, end_index_exclusive], [0, crop.rows])
}

function screenChecks(ctx) {
  const { page, checkCatalogue, evidence } = ctx
  const screens = {}
  const defaults = {}
  async function capture(name, witness) {
    const catalogue = await page.locator('main').getAttribute('data-catalogue')
    checkCatalogue(catalogue)
    if (await page.locator('.studio-map').count()) {
      await page.locator('.studio-map[data-painted="true"]').waitFor()
    }
    if (witness) {
      await witness.scrollIntoViewIfNeeded()
      assert.ok(await witness.isVisible(), 'Screenshot witness outside the rendered page: ' + name)
    }
    const filename = 'prepare-' + name + '.png'
    const png = await page.screenshot({ path: join(evidence, filename), fullPage: true, animations: 'disabled' })
    assert.deepEqual([...png.subarray(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10])
    screens[name] = { filename, catalogue, sha256: sha(png) }
  }
  async function checkDefaults(name, controls = [], { blank = [], edited = [] } = {}) {
    // Infer prefilled values from the actual controls before inspecting their disclosure attributes.
    const labels = await page.locator('.preparation .editor-scroll')
      .locator('input:visible, select:visible, textarea:visible').evaluateAll((nodes, { blank, edited }) =>
        nodes.flatMap(node => {
          if (node.type === 'file' || (node.type === 'radio' && !node.checked)) return []
          if (edited.some(selector => node.matches(selector))) return []
          const label = node.getAttribute('aria-label') || node.id || node.name || node.closest('label')?.innerText.trim()
          const value = ['checkbox', 'radio'].includes(node.type) ? String(node.checked) : node.value
          if (value === '' && !blank.includes(label)) return []
          const rationale = node.getAttribute('data-rationale')
          const explanation = node.getAttribute('aria-describedby')?.split(' ').map(id => document.getElementById(id))
            .find(element => element?.textContent.includes(rationale)) ||
            [...(node.closest('label')?.querySelectorAll('small') ?? []),
              ...(node.closest('fieldset')?.querySelectorAll('p') ?? [])]
              .find(element => element.textContent.includes(rationale))
          return [{
            label, value, marker: node.getAttribute('data-default'), rationale,
            explanationVisible: Boolean(explanation?.checkVisibility()),
          }]
        }), { blank, edited })
    assert.ok(labels.length, `No explicit defaults on ${name}`)
    for (const { label, marker, rationale, explanationVisible } of labels) {
      assert.ok(label, 'Default without a label')
      assert.notEqual(marker, null, 'Missing default indicator for ' + label)
      assert.ok(rationale?.trim(), 'Missing rationale for ' + label)
      assert.ok(explanationVisible, 'Rationale is hidden for ' + label)
    }
    for (const label of controls) {
      const field = page.getByLabel(label, { exact: true })
      const marker = await field.getAttribute('data-default')
      assert.ok(marker?.trim(), label + ' has no default indicator')
      assert.ok(await field.getAttribute('data-rationale'), label + ' has no default rationale')
    }
    defaults[name] = labels
  }
  return { screens, defaults, capture, checkDefaults }
}

export async function replayPreparation({ browser, base, checkCatalogue, evidence, local, root }) {
  const page = await browser.newPage({
    viewport: { width: 1440, height: 960 }, serviceWorkers: 'block', locale: 'en-GB',
  })
  const errors = []
  const blocked = []
  const offline = { validation: false, requests: 0 }
  page.setDefaultTimeout(12000)
  page.on('pageerror', err => errors.push(err.message))
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== base) {
      blocked.push(url.origin + url.pathname)
      return route.abort('internetdisconnected')
    }
    if (offline.validation && url.pathname === '/api/v1/studio/validate') {
      offline.requests++
      return route.abort('internetdisconnected')
    }
    return route.continue()
  })

  const safety = screenChecks({ page, checkCatalogue, evidence })
  const button = name => page.getByRole('button', { name, exact: true })
  async function post(path, status) {
    const response = await page.waitForResponse(item =>
      new URL(item.url()).pathname === path && item.request().method() === 'POST')
    assert.equal(response.status(), status, path + ' returned ' + await response.text())
    return {
      reply: await response.json(),
      request: response.request().postDataJSON(),
      headers: await response.request().allHeaders(),
    }
  }
  const ctx = { ...safety, page, button, post, local, root, sha, offline }
  const setSettings = async ({ name, duration, period, threads }) => {
    await button('Run settings').click()
    for (const [label, value] of [
      ['Study name', name], ['Duration (s)', duration], ['Save every (s)', period], ['Worker threads', threads],
    ]) {
      if (value !== undefined) await page.getByLabel(label, { exact: true }).fill(String(value))
    }
    await button('Apply settings').click()
  }

  try {
    const examplePath = '/api/v1/studio/examples/fictional-wave'
    const original = await (await local(examplePath)).text()
    await page.goto(base)
    await checkEmptyStudy(ctx)
    await page.locator('a[href="#/example/fictional-wave"]').click()
    await button('Prepare study').click()
    await checkExistingGrid(ctx, JSON.parse(original))
    const terrain = await importTerrain(ctx)
    await drawGeometry(ctx)
    await setConditions(ctx)
    await button('Run settings').click()
    const advanced = page.locator('summary').filter({ hasText: /^Advanced settings/ })
    const courant = page.getByLabel('Courant number', { exact: true })
    const courantLabel = courant.locator('..')
    assert.match(await advanced.innerText(), /4 total.*0 changed/)
    assert.equal(await courant.isVisible(), false)
    await ctx.capture('run-settings-advanced-collapsed', advanced)
    await advanced.click()
    await ctx.checkDefaults('run-settings', ['Study name', 'Duration (s)', 'Save every (s)', 'Worker threads'], {
      blank: ['Integration time limit (ms)'],
    })
    await ctx.capture('run-settings-defaults', courant)
    await courantLabel.getByText('Prefilled', { exact: true }).waitFor()
    const initialCourant = await courant.inputValue()
    await courant.fill(initialCourant === '0.5' ? '0.6' : '0.5')
    await courantLabel.getByText('Edited', { exact: true }).waitFor()
    assert.match(await advanced.innerText(), /4 total.*1 changed/)
    await ctx.capture('run-settings-advanced-edited', courant)
    await courant.fill(initialCourant)
    await button('Edit full study JSON').click()
    await ctx.checkDefaults('study-json', ['Study JSON'])
    await button('Discard edits').click()
    await setSettings({ name: preparedName, duration: 12, period: 3, threads: 2 })

    const saving = post('/api/v1/studio/studies', 200)
    await button('Save as new study').click()
    const saved = await saving
    assert.equal(saved.request.name, preparedName)
    assertDomain(saved.request.domain, terrain)
    assertConditions(saved.request)
    const savedStudy = await (await local('/api/v1/studio/studies/' + saved.reply.id)).json()
    assert.deepEqual(savedStudy, saved.reply)
    await page.getByRole('link', { name: 'Saved locally', exact: true }).waitFor()
    assert.equal(await (await local(examplePath)).text(), original)
    await ctx.capture('saved-study')

    const runs = await runPreparation(ctx, setSettings, savedStudy.study, initialDepth)
    assert.deepEqual(errors, [], 'Browser errors during study preparation')
    assert.deepEqual(blocked, [], 'Unexpected non-local requests during study preparation')
    return {
      browser: browser.version(), renderer: 'canvas', defaults: safety.defaults, screens: safety.screens,
      terrain, savedStudy: { id: saved.reply.id, sha256: saved.reply.resolved_study_sha256 },
      requestsBlockedOutsideLoopback: blocked.length, offlineRequests: offline.requests, runs,
    }
  } catch (error) {
    await page.screenshot({ path: join(evidence, 'prepare-failure.png'), fullPage: true }).catch(() => {})
    console.error(errors, blocked, page.url(), await page.locator('body').innerText())
    throw error
  } finally {
    await page.close()
  }
}
