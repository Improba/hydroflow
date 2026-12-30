import assert from 'node:assert/strict'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { makeFixtures } from './read-fixtures.mjs'
import { sha } from './read-export.mjs'
import { button, checkMapPaint, checkRegisteredPaint, painted } from './read-map.mjs'
import {
  checkAbsentMask, checkDrawing, checkMissing, checkPartial, checkPoint, checkSection, checkViewSwitch,
} from './read-observations.mjs'

async function checkDocuments({ page, capture }) {
  await button(page, 'Model evidence and limits').click()
  const limits = page.getByRole('dialog', { name: 'Model limits', exact: true })
  await limits.locator('.doc-source').waitFor()
  await capture('run-model-limits')
  await page.keyboard.press('Escape')
  await limits.waitFor({ state: 'hidden' })
  await button(page, 'Diagnostics').click()
  await page.getByRole('region', { name: 'Diagnostics' }).getByText('Volume residual', { exact: true }).waitFor()
  await capture('diagnostic-evidence')
  for (const [title, key] of [['2D model sheet', 'model-sheet'], ['Validation matrix', 'validation-matrix']]) {
    await button(page, title).click()
    const dialog = page.getByRole('dialog', { name: title, exact: true })
    await dialog.locator('.doc-source').waitFor()
    await capture(key)
    await page.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
  }
}

async function replay(browser, renderer, fixtures, env, report) {
  const { base, evidence, checkCatalogue } = env
  const page = await browser.newPage({
    viewport: { width: 1440, height: 960 }, deviceScaleFactor: 1, serviceWorkers: 'block', locale: 'en-GB',
  })
  page.setDefaultTimeout(12000)
  page.on('pageerror', error => report.errors.push(error.message))
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin === base) return route.continue()
    report.blocked.push(url.origin)
    return route.abort()
  })
  let fixtureName
  async function open(key) {
    fixtureName = key
    const fixture = fixtures[key]
    // Load the archive through a fresh document, including when repeating an
    // archive with a different observation. No browser storage is prefilled.
    await page.goto(base + '/#/run/' + fixture.id, { waitUntil: 'domcontentloaded' })
    await page.reload({ waitUntil: 'domcontentloaded' })
    await page.getByRole('heading', { name: fixture.study.name, exact: true }).waitFor()
    await painted(page, renderer)
    assert.equal(await button(page, 'Plan').getAttribute('aria-pressed'), 'true')
    return fixture
  }
  async function screenshot(name) {
    const file = 'read-' + renderer + '-' + fixtureName + '-' + name + '.png'
    const bytes = await page.screenshot({ path: join(evidence, file), fullPage: true, animations: 'disabled' })
    report.screenshots[file] = { sha256: sha(bytes), run: fixtures[fixtureName]?.id }
  }
  async function capture(name) {
    checkCatalogue(await page.locator('main').getAttribute('data-catalogue'))
    await page.locator('.studio-map[data-painted="true"]').waitFor()
    await page.locator('.map-notice').waitFor({ state: 'hidden' })
    await screenshot(name)
  }
  const ctx = { page, renderer, capture }
  try {
    report.absent = await checkAbsentMask(ctx, await open('baseline'))
    report.paint = await checkMapPaint(ctx, await open('baseline'))
    const registered = await open('registered')
    report.registeredPaint = await checkRegisteredPaint(ctx, registered)
    report.point = await checkPoint(ctx, registered)
    await checkViewSwitch(ctx, registered, report.point)
    report.section = await checkSection(ctx, registered, report.point.frame)
    await checkDrawing(ctx, registered)
    if (renderer === 'giro3d') await checkDocuments(ctx)
    report.missing = await checkMissing(ctx, await open('missing'))
    report.partial = await checkPartial(ctx, await open('partial'))
    assert.deepEqual(report.errors, [])
    assert.deepEqual(report.blocked, [])
  } catch (error) {
    await screenshot('failure').catch(() => {})
    console.error(renderer, fixtureName, page.url(), await page.locator('body').innerText())
    throw error
  } finally {
    await page.close()
  }
}

export async function replayReadings(env) {
  const { chromium, evidence, revision } = env
  const result = { revision, fixtures: {}, browsers: [] }
  try {
    const fixtures = await makeFixtures(env)
    for (const [name, fixture] of Object.entries(fixtures)) {
      result.fixtures[name] = {
        id: fixture.id, study: fixture.study.name, studySha256: fixture.archive.manifest.resolved_study_sha256,
        exports: [fixture.fields, fixture.series].map(({ file, artifact }) => ({ file, ...artifact })),
        peaks: fixture.peaks.reports,
      }
    }
    for (const renderer of ['giro3d', 'canvas']) {
      const browser = await chromium.launch({ channel: 'chrome', args: [
        '--disable-background-networking', renderer === 'canvas' ? '--disable-webgl' : '--enable-unsafe-swiftshader',
      ] })
      const report = { chrome: browser.version(), renderer, screenshots: {}, blocked: [], errors: [] }
      result.browsers.push(report)
      try {
        await replay(browser, renderer, fixtures, env, report)
      } finally {
        await browser.close()
      }
    }
    result.passed = true
  } catch (error) {
    result.passed = false
    result.error = String(error)
    throw error
  } finally {
    await writeFile(join(evidence, 'readings.json'), JSON.stringify(result, null, 2) + '\n')
  }
}
