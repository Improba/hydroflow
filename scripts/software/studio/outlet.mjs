import assert from 'node:assert/strict'
import { join } from 'node:path'

const wall = { kind: 'wall' }
const outflow = { kind: 'hydraulic', value: 'outflow' }

export async function replayOutlet({ browser, base, checkCatalogue, evidence, local, study }) {
  const page = await browser.newPage({
    viewport: { width: 1440, height: 960 }, serviceWorkers: 'block', locale: 'en-GB',
  })
  page.setDefaultTimeout(12000)
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.route('**/*', route => {
    const { origin } = new URL(route.request().url())
    if (origin === base) return route.continue()
    errors.push('Unexpected request to ' + origin)
    return route.abort('internetdisconnected')
  })

  const fixture = structuredClone(study)
  fixture.name = 'Fictional valley: segmented western boundary'
  const originalIndex = fixture.conditions.boundaries.findIndex(item => item.edge === 'west')
  fixture.conditions.boundaries.splice(originalIndex, 1,
    { edge: 'west', start_index: 0, end_index_exclusive: 4, condition: wall },
    { edge: 'west', start_index: 4, end_index_exclusive: 12, condition: outflow })
  const button = name => page.getByRole('button', { name, exact: true })
  const selector = page.getByLabel('West segment', { exact: true })
  const condition = page.getByLabel('West segment condition', { exact: true })
  const screens = {}
  async function capture(label) {
    await page.locator('.studio-map[data-painted="true"]').waitFor()
    await page.locator('#conditions-edge-panel').scrollIntoViewIfNeeded()
    const catalogue = await page.locator('main').getAttribute('data-catalogue')
    checkCatalogue(catalogue)
    const filename = 'outlet-' + label + '.png'
    await page.screenshot({ path: join(evidence, filename), fullPage: true, animations: 'disabled' })
    screens[label] = { filename, catalogue }
  }

  async function openBoundary() {
    await button('Prepare study').click()
    await button('Flow conditions').click()
    await button('West 2 segments').click()
  }

  async function savedStudy(id) {
    const result = await (await local('/api/v1/studio/studies/' + id)).json()
    return result.study
  }

  try {
    await page.goto(base)
    const chooser = page.waitForEvent('filechooser')
    await button('Open study file').click()
    await (await chooser).setFiles({
      name: 'segmented-valley.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(fixture)),
    })
    await page.waitForURL(/#\/study\/[^/]+$/)
    const originalId = page.url().split('/').at(-1)
    assert.deepEqual(await savedStudy(originalId), fixture)
    await openBoundary()
    assert.deepEqual(await selector.locator('option').allTextContents(), [
      'Rows 1 to 4 · Mirror wall', 'Rows 5 to 12 · Free outflow',
    ])
    assert.deepEqual(await condition.locator('option').allTextContents(), [
      'Mirror wall', 'Free outflow', 'Prescribed level', 'Prescribed inflow',
    ])
    assert.equal(await condition.inputValue(), 'wall')
    await page.getByText('Rows increase from north to south. Northing 6,600,000.75 to 6,599,960.75 m · 40 m along the edge.', { exact: true }).waitFor()
    await capture('north-wall')

    await selector.selectOption('1')
    assert.equal(await condition.inputValue(), 'outflow')
    await page.getByText('Rows increase from north to south. Northing 6,599,960.75 to 6,599,880.75 m · 80 m along the edge.', { exact: true }).waitFor()
    await capture('south-free-outflow')

    await selector.selectOption('0')
    await condition.selectOption('outflow')
    assert.ok(await selector.isDisabled())
    assert.ok(await button('Save as new study').isDisabled())
    await button('Apply boundary').click()
    await button('Save as new study').click()
    const savedLink = page.getByRole('link', { name: 'Saved locally', exact: true })
    await savedLink.waitFor()
    const editedHref = await savedLink.getAttribute('href')
    const editedId = editedHref.split('/').at(-1)
    assert.notEqual(editedId, originalId)
    const expected = structuredClone(fixture)
    expected.conditions.boundaries[originalIndex].condition = outflow
    assert.deepEqual(await savedStudy(editedId), expected)
    assert.deepEqual(await savedStudy(originalId), fixture)

    await page.goto(base + '/' + editedHref)
    await openBoundary()
    assert.deepEqual(await selector.locator('option').allTextContents(), [
      'Rows 1 to 4 · Free outflow', 'Rows 5 to 12 · Free outflow',
    ])
    assert.equal(await condition.inputValue(), 'outflow')
    await capture('reopened-north-free-outflow')
    assert.deepEqual(errors, [])
    return { originalId, editedId, before: fixture.conditions.boundaries, after: expected.conditions.boundaries, screens }
  } catch (error) {
    await page.screenshot({ path: join(evidence, 'outlet-failure.png'), fullPage: true }).catch(() => {})
    console.error(errors, page.url(), await page.locator('body').innerText())
    throw error
  } finally {
    await page.close()
  }
}
