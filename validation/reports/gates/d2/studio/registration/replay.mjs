import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { cp, mkdir, mkdtemp, readdir, readFile, realpath, rm, symlink, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { basename, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { gunzipSync } from 'node:zlib'

const repo = fileURLToPath(new URL('../../../../../../', import.meta.url))
const archive = join(repo, 'docs/design/mockups/field/extract')
const front = join(repo, 'front')
const [playwrightDirectory, outputDirectory] = process.argv.slice(2)
if (!playwrightDirectory || !outputDirectory) {
  throw new Error('Usage: node replay.mjs <D1 trial dependency directory> <empty output directory>')
}
const playwright = await realpath(join(playwrightDirectory, 'node_modules/playwright/index.mjs'))
const { chromium } = await import(pathToFileURL(playwright).href)
const { build, preview } = await import(pathToFileURL(join(front, 'node_modules/vite/dist/node/index.js')).href)
const hash = data => createHash('sha256').update(data).digest('hex')
const work = await mkdtemp(join(tmpdir(), 'hydroflow-registration-'))
const publicDir = join(work, 'public')
const host = '127.0.0.1'
let browser
let server

try {
  const manifestBytes = await readFile(join(archive, 'manifest.json'))
  const manifest = JSON.parse(manifestBytes)
  const source = manifest.sourceGrid
  const { nx: columns, ny: rows, dx, row: southRow, column: westColumn } = manifest.grid
  assert.equal(source.crs, 'EPSG:2154')
  assert.equal(dx, source.pas_m)
  const west = source.emprise_m.xmin + westColumn * dx
  const south = source.emprise_m.ymin + southRow * dx
  const grid = { columns, rows, west, south, cellWidth: dx, cellHeight: dx, crs: source.crs }
  await mkdir(publicDir)

  const inputs = {}
  async function saveRaster(key, name) {
    const entry = manifest.archivedFiles[key]
    assert.equal(basename(entry.file), entry.file)
    const compressed = await readFile(join(archive, entry.file))
    const bytes = gunzipSync(compressed)
    assert.equal(hash(compressed), entry.gzipSha256)
    assert.equal(hash(bytes), entry.sha256)
    assert.equal(bytes.length, rows * columns * 4)
    const northFirst = Buffer.alloc(bytes.length)
    const stride = columns * 4
    for (let row = 0; row < rows; row++) {
      bytes.copy(northFirst, (rows - row - 1) * stride, row * stride, (row + 1) * stride)
    }
    await writeFile(join(publicDir, name), northFirst)
    inputs[entry.file] = { gzipSha256: entry.gzipSha256, sha256: entry.sha256 }
    return bytes
  }
  await saveRaster('terrain', 'terrain.f32')
  const depth = await saveRaster('150', 'depth.f32')
  const nextDepth = await saveRaster('420', 'next-depth.f32')
  const probeBytes = await readFile(join(archive, 'probes.json'))
  const probes = JSON.parse(probeBytes).sondes.map(probe => {
    const { ligne, colonne, x_m: x, y_m: y, nom: name } = probe
    const originalRow = ligne - southRow
    const column = colonne - westColumn
    const row = rows - originalRow - 1
    assert.equal(x, west + (column + 0.5) * dx)
    assert.equal(y, south + (originalRow + 0.5) * dx)
    const depthMetres = depth.readFloatLE((originalRow * columns + column) * 4)
    assert.equal(depthMetres, manifest.independentProbeDepthsAt150SecondsMetres[name])
    return { name, row, column, x, y, depthMetres }
  })
  await writeFile(join(publicDir, 'registration.json'), JSON.stringify({ grid, probes }))
  await cp(join(front, 'src/map'), join(work, 'map'), { recursive: true })
  await cp(join(front, 'tsconfig.json'), join(work, 'tsconfig.json'))
  await cp(new URL('./witness.tsx', import.meta.url), join(work, 'witness.tsx'))
  await symlink(join(front, 'node_modules'), join(work, 'node_modules'), 'dir')
  await writeFile(join(work, 'index.html'), '<!doctype html><meta charset="utf-8"><title>Studio registration witness</title><div id="root"></div><script type="module" src="/witness.tsx"></script>\n')
  const config = { root: work, configFile: false, publicDir, build: { target: 'esnext' } }
  await build(config)
  server = await preview({ ...config, preview: { host, port: 0 } })
  const { port } = server.httpServer.address()
  const origin = `http://${host}:${port}`

  browser = await chromium.launch({
    channel: 'chrome',
    args: ['--disable-background-networking', '--disable-sync', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
  })
  const viewport = { width: 1200, height: 1110 }
  const page = await browser.newPage({ viewport, serviceWorkers: 'block' })
  const offOriginRequests = []
  const pageErrors = []
  page.on('pageerror', error => pageErrors.push(error.message))
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin === origin) return route.continue()
    offOriginRequests.push(url.href)
    return route.abort()
  })
  const start = performance.now()
  await page.goto(origin)
  const map = page.locator('.studio-map')
  await map.locator('[data-renderer="giro3d"]').waitFor()
  await map.and(page.locator('[data-painted="true"]')).waitFor()
  const planReadyMs = Math.round(performance.now() - start)
  const box = await map.boundingBox()
  assert.ok(box)
  const scale = 0.88 * Math.min(box.width / (columns * dx), box.height / (rows * dx))
  const left = box.x + (box.width - columns * dx * scale) / 2
  const top = box.y + (box.height - rows * dx * scale) / 2
  const corners = []
  for (const [row, column] of [[0, 0], [0, columns - 1], [rows - 1, 0], [rows - 1, columns - 1]]) {
    await page.mouse.click(left + (column + 0.5) * dx * scale, top + (row + 0.5) * dx * scale)
    await page.locator('output').getByText(new RegExp(`^${row}/${column} `)).waitFor({ timeout: 5000 })
    corners.push({ row, column, observed: await page.locator('output').textContent() })
  }
  const readings = []
  let reliefRepaintMs
  await mkdir(outputDirectory, { recursive: true })
  assert.deepEqual(await readdir(outputDirectory), [], 'Use an empty output directory')
  for (const label of ['Plan', 'Relief']) {
    const mode = label.toLowerCase()
    const viewStart = performance.now()
    await page.getByRole('button', { name: label, exact: true }).click()
    await map.and(page.locator(`[data-view="${mode}"][data-painted="true"]`)).waitFor()
    if (mode === 'relief') reliefRepaintMs = Math.round(performance.now() - viewStart)
    for (const probe of probes) {
      const { name, row, column, depthMetres } = probe
      await page.getByRole('button', { name, exact: true }).click()
      const marker = map.locator(`.studio-map-pin[data-cell-index="${row * columns + column}"]`)
      await marker.waitFor()
      const bounds = await marker.boundingBox()
      const before = await map.boundingBox()
      assert.ok(bounds && before)
      await page.getByRole('button', { name: 'Clear probe' }).click()
      await marker.waitFor({ state: 'hidden' })
      assert.equal(await page.locator('output').textContent(), '')
      const after = await map.boundingBox()
      assert.ok(after)
      const click = [
        bounds.x + bounds.width / 2 - before.x + after.x,
        bounds.y + bounds.height / 2 - before.y + after.y,
      ]
      await page.mouse.click(...click)
      const expected = `${row}/${column} ${depthMetres}`
      const observed = await page.locator('output').textContent()
      assert.equal(observed, expected, `${label} pointer selection at ${name}, viewport point ${click.join(', ')}`)
      readings.push({ mode, ...probe, observed })
    }
    const { name, row, column } = probes[1]
    await page.getByRole('button', { name, exact: true }).click()
    await map.locator(`.studio-map-pin[data-cell-index="${row * columns + column}"]`).waitFor()
    await page.screenshot({ path: join(outputDirectory, `${mode}.png`) })
  }
  const { row, column } = probes[1]
  const offset = ((rows - row - 1) * columns + column) * 4
  const expectedDepthMetres = nextDepth.readFloatLE(offset)
  assert.notEqual(expectedDepthMetres, depth.readFloatLE(offset))
  const frameStart = performance.now()
  await page.getByRole('button', { name: '420 s', exact: true }).click()
  await page.getByRole('heading', { name: 'Archived Reyran extract · Water depth at 420 s' }).waitFor()
  await map.and(page.locator('[data-view="relief"][data-painted="true"]')).waitFor()
  const fieldRepaintMs = Math.round(performance.now() - frameStart)
  const observed = await page.locator('output').textContent()
  assert.equal(observed, `${row}/${column} ${expectedDepthMetres}`)
  const frameChange = { timeSeconds: 420, row, column, expectedDepthMetres, observed }
  assert.deepEqual(pageErrors, [])
  assert.deepEqual(offOriginRequests, [])
  const renderer = await map.locator('[data-renderer="giro3d"] canvas').evaluate(canvas => {
    const gl = canvas.getContext('webgl2')
    const info = gl?.getExtension('WEBGL_debug_renderer_info')
    return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : null
  })
  const report = {
    browser: browser.version(), renderer, viewport, planReadyMs, reliefRepaintMs, fieldRepaintMs, timeSeconds: 150, grid,
    frontLockSha256: hash(await readFile(join(front, 'package-lock.json'))),
    manifestSha256: hash(manifestBytes), probesSha256: hash(probeBytes), inputs, corners, readings, frameChange,
    offOriginRequests, pageErrors,
  }
  await writeFile(join(outputDirectory, 'report.json'), `${JSON.stringify(report, null, 2)}\n`)
} finally {
  await browser?.close()
  await server?.close()
  await rm(work, { recursive: true, force: true })
}
