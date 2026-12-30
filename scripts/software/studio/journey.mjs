import assert from 'node:assert/strict'
import { performance } from 'node:perf_hooks'

const exampleIds = ['fictional-wave', 'lake-at-rest', 'dummy-signal']

async function openHome(page) {
  await page.getByRole('navigation', { name: 'Studio navigation' }).getByRole('link', { name: 'Studies', exact: true }).click()
  await page.getByRole('heading', { name: 'Hydraulic studies', exact: true }).waitFor()
}

async function waitForMap(page, renderer) {
  await page.locator(`.studio-map[data-view="plan"] [data-renderer="${renderer}"]`).waitFor()
}

async function studyProperties(page, capture) {
  const tree = page.getByRole('complementary', { name: 'Study tree' })
  const sections = [
    { control: 'Terrain & bed', text: 'West boundary', shot: 'example-terrain' },
    { control: 'Flow conditions', text: 'Boundary segments', shot: 'example-conditions' },
    { control: 'Output fields', text: 'Storage interval', shot: 'example-outputs' },
    { control: 'Diagnostics', text: 'Diagnostics are available when you open a recorded run.', shot: 'example-diagnostics' },
  ]
  for (const section of sections) {
    await tree.getByRole('button', { name: section.control, exact: true }).click()
    await page.getByRole('region', { name: section.control, exact: true }).getByText(section.text, { exact: true }).waitFor()
    await capture(section.shot)
  }
  await page.getByRole('button', { name: 'Model limits', exact: true }).click()
  const document = page.getByRole('dialog', { name: 'Model limits' })
  await document.locator('.doc-source').waitFor()
  await capture('example-evidence')
  await page.keyboard.press('Escape')
  await document.waitFor({ state: 'hidden' })
}

async function createAndOpenStudy(page, capture, renderer, study) {
  const name = `Lake inspection ${renderer}`
  await page.getByRole('button', { name: 'New study', exact: true }).click()
  const dialog = page.getByRole('dialog', { name: 'Create a local study' })
  await dialog.getByLabel('Study name', { exact: true }).fill(name)
  await dialog.getByLabel('Starting study', { exact: true }).selectOption('lake-at-rest')
  await capture('create-study-dialog')
  await dialog.getByRole('button', { name: 'Create study', exact: true }).click()
  await page.getByRole('heading', { name, exact: true }).waitFor()
  await waitForMap(page, renderer)
  await capture('created-study')

  await openHome(page)
  await page.getByRole('region', { name: 'Saved studies' }).getByRole('link', { name: new RegExp(name) }).click()
  await page.getByRole('heading', { name, exact: true }).waitFor()
  await waitForMap(page, renderer)
  const viewport = page.viewportSize()
  assert.ok(viewport, 'The browser journey requires a controlled viewport')
  try {
    await page.setViewportSize({ width: 390, height: 844 })
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390)
    await capture('narrow-study')
  } finally {
    await page.setViewportSize(viewport)
  }

  await openHome(page)
  const home = page.getByRole('region', { name: 'Hydraulic studies', exact: true })
  const picker = home.locator('input[type="file"]')
  await picker.setInputFiles({ name: 'invalid-study.json', mimeType: 'application/json', buffer: Buffer.from('{}') })
  await page.getByRole('alert').getByText(/Could not open invalid-study\.json/).waitFor()
  assert.match(new URL(page.url()).hash, /^#\/?$/)
  await capture('rejected-study-file')

  const imported = { ...study, name: `Imported valley ${renderer}` }
  await picker.setInputFiles({ name: 'valley-study.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(imported)) })
  await page.getByRole('heading', { name: imported.name, exact: true }).waitFor()
  await waitForMap(page, renderer)
  await capture('imported-study-file')
}

export async function journey(page, capture, renderer, runId, study) {
  await page.getByRole('heading', { name: 'Hydraulic studies', exact: true }).waitFor()
  await page.locator(`a[href="#/example/${exampleIds[0]}"]`).waitFor()
  await page.getByText('Open any bundled example offline.', { exact: true }).waitFor()
  const reyran = page.getByRole('article', { name: 'Fictional Reyran gorge exercise' })
  await reyran.getByText('data/examples/reyran/README.md', { exact: true }).waitFor()
  await reyran.getByText(/Preparation works offline once you have the six IGN terrain tiles/).waitFor()
  await reyran.getByText('baseline.json', { exact: true }).waitFor()
  await reyran.getByRole('button', { name: 'Open prepared Reyran study', exact: true }).waitFor()
  await capture('home')
  const examples = []
  for (const id of exampleIds) {
    const example = page.locator(`a[href="#/example/${id}"]`)
    await example.waitFor()
    const start = performance.now()
    await example.click()
    await waitForMap(page, renderer)
    examples.push({ id, ms: performance.now() - start })
    await capture(`example-${id}`)
    if (id === 'fictional-wave') await studyProperties(page, capture)
    await openHome(page)
  }

  await createAndOpenStudy(page, capture, renderer, study)
  await page.getByRole('navigation', { name: 'Studio navigation' }).getByRole('link', { name: 'Run history', exact: true }).click()
  await page.getByRole('heading', { name: 'Local runs', exact: true }).waitFor()
  const run = page.getByRole('link', { name: runId, exact: true })
  await run.waitFor()
  await capture('run-history')
  await run.click()
  await page.getByRole('heading', { name: study.name, exact: true }).waitFor()
  await waitForMap(page, renderer)
  await page.getByRole('complementary', { name: 'Study tree' }).getByRole('button', { name: 'Diagnostics', exact: true }).click()
  await page.getByRole('region', { name: 'Diagnostics', exact: true }).getByText('Volume residual', { exact: true }).waitFor()
  await capture('run-diagnostics')
  await page.getByRole('complementary', { name: 'Study tree' }).getByRole('button', { name: 'Overview', exact: true }).click()
  await page.getByRole('slider', { name: 'Saved time' }).waitFor()
  await page.locator('.studio-map-legend').getByText('Water depth (m)', { exact: true }).waitFor()
  assert.equal(await page.getByRole('slider', { name: 'Saved time' }).inputValue(), '0')
  assert.equal(await page.getByRole('combobox', { name: 'Map quantity' }).inputValue(), 'depth')
  await capture('archived-run')
  return examples
}
