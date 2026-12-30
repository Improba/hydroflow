import assert from 'node:assert/strict'
import { spawn, execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { once } from 'node:events'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { get } from 'node:http'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import { chromium } from 'playwright'
import { paintedDepths } from './pixels.mjs'
import { journey } from './journey.mjs'
import { inspectHistory } from './history.mjs'
import { replayPreparation } from './prepare.mjs'
import { replayReadings } from './read-check.mjs'
import { replayComparison } from './compare-check.mjs'
import { replayOutlet } from './outlet.mjs'

const target = process.argv[2] ?? 'target/ci'
const catalogue = await readFile('docs/PRODUCT.md', 'utf8')
const ids = new Set(Array.from(catalogue.matchAll(/^\| (F-[A-Z0-9]+-\d+) \|/gm), m => m[1]))
function checkCatalogue(value) {
  assert.ok(value)
  for (const id of value.split(' ')) assert.ok(ids.has(id), 'Missing product entry ' + id)
}
assert.throws(() => checkCatalogue('F-STU-' + '000'), /Missing product entry/)
assert.throws(() => checkCatalogue(null))
await mkdir('.work', { recursive: true })
const evidence = await mkdtemp('.work/studio-check-')
const root = join(evidence, 'runs')
const revision = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()
const measurements = []
const server = spawn(join(target, 'hydroflow-server'), [
  '--root', root, '--port', '0', '--studio-dir', 'front/dist',
], { stdio: ['ignore', 'pipe', 'inherit'] })
const exited = once(server, 'exit')
const lines = createInterface({ input: server.stdout })
let base
async function local(path, init) {
  const response = await fetch(base + path, { signal: AbortSignal.timeout(30000), ...init })
  assert.ok(response.ok, path + ' returned HTTP ' + response.status)
  return response
}

async function launch(study) {
  const { run_id: id } = await (await local('/api/v1/runs', {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(study),
  })).json()
  await (await local(`/api/v1/runs/${id}/events`)).text()
  const archive = await (await local(`/api/v1/studio/runs/${id}`)).json()
  assert.equal(archive.manifest.state, 'completed')
  assert.equal(archive.frame_count, 21)
  return id
}

async function prepare() {
  const [url] = await once(lines, 'line', { signal: AbortSignal.timeout(8000) })
  assert.match(url, /^http:\/\/127\.0\.0\.1:\d+$/)
  base = url
  const refused = await new Promise((resolve, reject) => {
    get(base, { headers: { Host: 'outside.invalid' } }, response => {
      response.resume()
      resolve(response.statusCode)
    }).on('error', reject)
  })
  assert.equal(refused, 403)
  const notices = await local('/THIRD-PARTY-NOTICES.md')
  assert.match(notices.headers.get('content-type'), /^text\/plain/)
  assert.match(await notices.text(), /@giro3d\/giro3d/)
  const study = await (await local('/api/v1/studio/examples/fictional-wave')).json()
  await inspectHistory({ chromium, base, checkCatalogue, evidence, local, study, revision })
  const id = await launch(study)
  const velocity = structuredClone(study)
  velocity.outputs.fields = study.outputs.fields.filter(field => field.name === 'velocity_east')
  const velocityId = await launch(velocity)
  const initial = study.conditions.initial.depth_m
  assert.ok(initial.some(depth => depth === 0) && initial.some(depth => depth > 0))
  const raw = await local(`/api/v1/studio/runs/${velocityId}/frames/0/velocity_east`)
  const values = new Float64Array(await raw.arrayBuffer())
  assert.equal(values.length, initial.length)
  assert.ok(values.every(value => value === 0))
  return { id, study, velocityId }
}

async function checkReading(page, id, index) {
  const cell = page.locator('.cell-reading > strong')
  await cell.waitFor()
  await page.locator('.map-notice').waitFor({ state: 'hidden' })
  const label = await cell.innerText()
  const [, col, row] = /^Cell (\d+), (\d+)$/.exec(label)
  assert.ok(col > 0 && col <= 30 && row > 0 && row <= 12)
  const field = await local(`/api/v1/studio/runs/${id}/frames/${index}/depth`)
  const bytes = Buffer.from(await field.arrayBuffer())
  assert.equal(bytes.length, 30 * 12 * 8)
  const sha = createHash('sha256').update(bytes).digest('hex')
  assert.equal(field.headers.get('etag'), '"' + sha + '"')
  const depth = bytes.readDoubleLE(8 * ((row - 1) * 30 + (+col - 1)))
  const text = await page.locator('.cell-value').innerText()
  assert.match(text, / m$/)
  const reported = Number(text.slice(0, -2).replaceAll(',', ''))
  assert.ok(Math.abs(depth - reported) <= Math.abs(depth) * 5e-6, `${text} differs from ${depth}`)
  assert.equal(await page.locator('#timeline-slider').inputValue(), String(index))
  assert.equal(await page.locator('.quantity-select select').inputValue(), 'depth')
  return { label, index, sha, text }
}

async function paint(page, id, index, relief = false) {
  await page.locator('.studio-map[data-painted="true"]').waitFor()
  const field = await local(`/api/v1/studio/runs/${id}/frames/${index}/depth`)
  return paintedDepths(page, Buffer.from(await field.arrayBuffer()), relief)
}

async function dryPatch(page) {
  // At 2 s the eastern part of this fixture is dry. Keep the sample well
  // inside the ground and away from the pin, consent control and legend.
  const map = page.locator('.studio-map[data-painted="true"]')
  await map.waitFor()
  const box = await map.boundingBox()
  const clip = {
    x: Math.round(box.x + 0.8 * box.width), y: Math.round(box.y + 0.48 * box.height),
    width: 16, height: 16,
  }
  return createHash('sha256').update(await page.screenshot({ clip })).digest('hex')
}

async function mapChecks(page, capture, renderer, id, requests) {
  const button = name => page.getByRole('button', { name, exact: true })
  assert.equal(await button('Plan').getAttribute('aria-pressed'), 'true')
  await page.locator('.studio-map[data-view="plan"]').click()
  await checkReading(page, id, 0)
  await button('Next saved frame').click()
  const point = await checkReading(page, id, 1)
  const planPaint = await paint(page, id, 1)
  await capture('plan')
  await button('Relief').click()
  if (renderer === 'canvas') {
    await page.getByText(/Relief unavailable/).waitFor()
    await page.locator('.studio-map[data-view="plan"]').waitFor()
  } else {
    await page.locator('.studio-map[data-view="relief"]').waitFor()
  }
  assert.deepEqual(await checkReading(page, id, 1), point)
  const reliefPaint = await paint(page, id, 1, renderer === 'giro3d')
  await capture('relief')
  await button('Plan').click()
  await page.locator('.studio-map[data-view="plan"]').waitFor()
  assert.deepEqual(await checkReading(page, id, 1), point)
  await page.getByText('Basemap off').click()
  const localPatch = await dryPatch(page)
  await capture('consent')
  assert.equal(requests.length, 0)
  await button('Enable Plan IGN').click()
  await page.getByText(/Open Licence 2.0/).waitFor()
  assert.equal(requests.length, 1)
  const imageryPatch = await dryPatch(page)
  assert.notEqual(imageryPatch, localPatch)
  await capture('fixture')
  await button('Disable basemap').click()
  assert.equal(await dryPatch(page), localPatch)
  await page.getByText('Basemap off').click()
  assert.equal(requests.length, 1)
  await button('Enable Plan IGN').click()
  await page.getByText(/Plan IGN unavailable/).waitFor()
  await capture('outage')
  await button('Disable basemap').click()
  await button('Play saved frames').click()
  await page.waitForFunction(() => Number(document.querySelector('#timeline-slider').value) >= 2)
  await button('Pause playback').click()
  await page.locator('#timeline-slider').press('End')
  const last = await checkReading(page, id, 20)
  assert.equal(last.label, point.label)
  assert.notEqual(last.sha, point.sha)
  const lastPaint = await paint(page, id, 20)
  await capture('last')
  assert.equal(requests.length, 2)
  return { point, last, planPaint, reliefPaint, lastPaint, localPatch, imageryPatch }
}

async function replay(renderer, id, study, velocityId) {
  const args = ['--disable-background-networking',
    renderer === 'canvas' ? '--disable-webgl' : '--enable-unsafe-swiftshader']
  const browser = await chromium.launch({ channel: 'chrome', args })
  try {
    const page = await browser.newPage({
      viewport: { width: 1440, height: 960 }, serviceWorkers: 'block', locale: 'en-GB',
    })
    page.setDefaultTimeout(12000)
    const errors = []
    const requests = []
    page.on('pageerror', err => errors.push(err.message))
    await page.route('**/*', async route => {
      const request = route.request()
      const url = new URL(request.url())
      if (url.origin === base) return route.continue()
      if (url.origin + url.pathname !== 'https://data.geopf.fr/wms-r') {
        errors.push('Unexpected request to ' + url.origin)
        return route.abort()
      }
      requests.push({ query: Object.fromEntries(url.searchParams), headers: request.headers() })
      if (requests.length !== 1) return route.abort('internetdisconnected')
      const png = await page.evaluate(() => {
        const c = document.createElement('canvas')
        c.width = 1024
        c.height = 410
        const ctx = c.getContext('2d')
        ctx.fillStyle = '#ece6d0'
        ctx.fillRect(0, 0, c.width, c.height)
        ctx.fillStyle = '#d1d9bf'
        ctx.fillRect(0, 0, 512, 205)
        return c.toDataURL().split(',')[1]
      })
      return route.fulfill({
        contentType: 'image/png', headers: { 'Access-Control-Allow-Origin': base },
        body: Buffer.from(png, 'base64'),
      })
    })
    const screenshot = name => page.screenshot({
      path: join(evidence, renderer + '-' + name + '.png'), fullPage: true, animations: 'disabled',
    })
    const screens = {}
    async function capture(name) {
      const value = await page.locator('main').getAttribute('data-catalogue')
      checkCatalogue(value)
      if (await page.locator('.studio-map').count()) {
        await page.locator('.studio-map[data-painted="true"]').waitFor()
      }
      screens[name] = value
      await screenshot(name)
    }
    try {
      await page.goto(base)
      const examples = await journey(page, capture, renderer, id, study)
      assert.deepEqual(examples.map(row => row.id).sort(), ['dummy-signal', 'fictional-wave', 'lake-at-rest'])
      for (const { id, ms } of examples) {
        assert.ok(Number.isFinite(ms) && ms > 0)
        measurements.push({ revision, browser: browser.version(), renderer, example: id, opening_ms: ms })
      }
      const samples = await mapChecks(page, capture, renderer, id, requests)
      await page.goto(base + '/#/run/' + velocityId)
      await page.getByText(/Depth was not saved/).waitFor()
      await page.locator(`.studio-map[data-painted="true"] [data-renderer="${renderer}"]`).waitFor()
      await page.locator('.studio-map').click()
      for (const name of ['Selected grid cell', 'Point time series']) {
        await page.getByLabel(name, { exact: true }).getByText('0 m/s', { exact: true }).waitFor()
      }
      assert.equal(await page.locator('.studio-map-legend-values').count(), 0)
      await capture('velocity-only')
      assert.equal(requests.length, 2)
      for (const { query, headers } of requests) {
        assert.equal(query.BBOX, '700000.25,6599880.75,700300.25,6600000.75')
        assert.equal(query.CRS, 'EPSG:2154')
        assert.equal(query.LAYERS, 'GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2')
        assert.equal(query.WIDTH, '1024')
        assert.equal(query.HEIGHT, '410')
        assert.equal(headers.cookie, undefined)
        assert.equal(headers.referer, undefined)
      }
      assert.deepEqual(errors, [])
      return { renderer, screens, samples, intercepted: requests.length }
    } catch (error) {
      await screenshot('failure').catch(() => {})
      console.error(errors, page.url(), await page.locator('body').innerText())
      throw error
    }
  } finally {
    await browser.close()
  }
}

console.log('Studio evidence at ' + evidence)
try {
  const { id, study, velocityId } = await prepare()
  const records = []
  for (const renderer of ['giro3d', 'canvas']) records.push(await replay(renderer, id, study, velocityId))
  await replayReadings({ chromium, base, checkCatalogue, evidence, local, revision, id, study })
  const browser = await chromium.launch({
    channel: 'chrome', args: ['--disable-background-networking', '--disable-webgl'],
  })
  try {
    const preparation = await replayPreparation({ browser, base, checkCatalogue, evidence, local, root })
    await writeFile(join(evidence, 'preparation.json'), JSON.stringify({ revision, ...preparation }, null, 2) + '\n')
    await replayComparison({
      browser, base, checkCatalogue, evidence, local, revision, root, study, target,
      unconvergedId: preparation.runs.unconverged.id,
    })
    const outlet = await replayOutlet({ browser, base, checkCatalogue, evidence, local, study })
    await writeFile(join(evidence, 'outlet.json'), JSON.stringify({ revision, ...outlet }, null, 2) + '\n')
  } finally {
    await browser.close()
  }
  await writeFile(join(evidence, 'checks.json'), JSON.stringify({ revision, records }, null, 2) + '\n')
  await writeFile(join(evidence, 'measurements.jsonl'), measurements.map(row => JSON.stringify(row) + '\n').join(''))
  console.log('Studio checks passed with local imagery fixtures and external requests blocked.')
} finally {
  lines.close()
  if (server.exitCode === null) server.kill()
  await exited
  await rm(root, { recursive: true, force: true })
}
