import assert from 'node:assert/strict'
import { button } from './compare-fixtures.mjs'
import { timeline } from './compare-maps.mjs'

const minContrast = 4.5
const minTarget = 44

async function contrast(locator) {
  const result = await locator.evaluate(element => {
    const colour = style => style.match(/[\d.]+/g).map(Number)
    const luminance = rgb => rgb.slice(0, 3).map(component => {
      const value = component / 255
      return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
    }).reduce((sum, component, i) => sum + component * [0.2126, 0.7152, 0.0722][i], 0)
    const foreground = colour(getComputedStyle(element).color)
    let background
    for (let ancestor = element; ancestor; ancestor = ancestor.parentElement) {
      const rgb = colour(getComputedStyle(ancestor).backgroundColor)
      if (rgb.length === 3 || rgb[3] === 1) {
        background = rgb
        break
      }
    }
    const a = luminance(foreground)
    const b = luminance(background ?? [255, 255, 255])
    return {
      foreground, background: background ?? [255, 255, 255],
      ratio: Math.floor((Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05) * 100) / 100,
    }
  })
  assert.ok(result.ratio >= minContrast, `Text contrast ${result.ratio}: ${await locator.innerText()}`)
  return result
}

async function viewport(page) {
  const dimensions = await page.evaluate(() => ({
    viewport: document.documentElement.clientWidth,
    page: document.documentElement.scrollWidth,
    main: document.querySelector('main').getBoundingClientRect().width,
  }))
  assert.ok(dimensions.page <= dimensions.viewport, 'Page overflows horizontally: ' + JSON.stringify(dimensions))
  return dimensions
}

async function measure(page, name, control) {
  await control.scrollIntoViewIfNeeded()
  const bounds = await control.boundingBox()
  assert.ok(bounds && await control.isVisible(), name + ' is not visible')
  const { x, y, width, height } = bounds
  const screen = page.viewportSize()
  assert.ok(x >= 0 && x + width <= screen.width && y >= 0 && y + height <= screen.height,
    `${name} clipped at ${screen.width}px: ${JSON.stringify(bounds)}`)
  return { name, width, height }
}

export async function checkCompareLayouts(page, capture) {
  const toolbar = page.getByRole('group', { name: 'Map view' })
  const evidence = page.getByTestId('comparison-evidence')
  const readEvidence = button(evidence, 'Model evidence and limits')
  const notice = evidence.locator('p')
  await notice.getByText(/Qualified transient validation is still pending/).waitFor()
  const all = []
  const original = page.viewportSize()
  try {
    for (const width of [390, 320]) {
      await page.setViewportSize({ width, height: 844 })
      const dimensions = await viewport(page)
      const mapBounds = await page.locator('.comparison-map-pane').evaluateAll(panes =>
        panes.map(pane => {
          const { left, top, width } = pane.getBoundingClientRect()
          return { left, top, width }
        }))
      assert.equal(mapBounds.length, 3)
      assert.ok(mapBounds.every(({ left, width }) => left >= 0 && left + width <= dimensions.viewport))
      assert.ok(mapBounds[0].top < mapBounds[1].top && mapBounds[1].top < mapBounds[2].top)
      const controls = [
        ['Run A', page.getByLabel('Run A', { exact: true })],
        ['Run B', page.getByLabel('Run B', { exact: true })],
        ['Compare runs', button(page, 'Compare runs')],
        ['Map quantity', page.getByRole('combobox', { name: 'Map quantity', exact: true })],
        ['Plan', button(toolbar, 'Plan')],
        ['Relief', button(toolbar, 'Relief')],
        ['Previous saved frame', button(page, 'Previous saved frame')],
        ['Play saved frames', button(page, 'Play saved frames')],
        ['Next saved frame', button(page, 'Next saved frame')],
        ['Saved time', timeline(page)],
        ['Probe', page.getByRole('combobox', { name: 'Probe', exact: true })],
        ['Probe quantity', page.getByRole('combobox', { name: 'Probe quantity', exact: true })],
        ['Model evidence and limits', readEvidence],
      ]
      const targets = []
      for (const [name, control] of controls) {
        const metrics = await measure(page, name, control)
        assert.ok(metrics.width >= minTarget && metrics.height >= minTarget,
          `${name} below ${minTarget} CSS px: ${metrics.width} × ${metrics.height}`)
        targets.push(metrics)
      }

      const text = [
        ['Run completeness', page.getByTestId('comparison-quality-a').locator('strong')],
        ['Research notice', notice],
        ['Selected time', page.getByLabel('Selected elapsed time', { exact: true })],
        ['Probe applicability', page.getByTestId('probe-applicability').first()],
        ['Assumption heading', page.getByRole('heading', { name: 'Differing assumptions', exact: true })],
        ['Compare action', button(page, 'Compare runs')],
      ]
      const colours = []
      for (const [name, element] of text) colours.push({ name, ...await contrast(element) })
      await capture('narrow-' + width)

      await readEvidence.click()
      const dialog = page.getByRole('dialog', { name: 'Model limits', exact: true })
      const source = dialog.locator('.doc-source')
      await source.waitFor()
      await dialog.getByRole('heading', { name: 'Applicability at a glance' }).waitFor()
      const close = button(dialog, 'Close dialog')
      const closeTarget = await measure(page, 'Close dialog', close)
      const evidenceView = await viewport(page)
      const evidenceContrast = await contrast(source)
      await capture('narrow-model-limits-' + width)
      await close.click()
      await dialog.waitFor({ state: 'hidden' })
      all.push({ width, dimensions, mapBounds, targets, contrast: colours, closeTarget, evidenceView, evidenceContrast })
    }
    return all
  } finally {
    await page.setViewportSize(original)
  }
}
