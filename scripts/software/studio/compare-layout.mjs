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

const summaryColumns = [
  'Quantity', 'Paired samples', 'Maximum absolute difference', 'Mean absolute difference', 'Mean B − A',
]
const hydraulicQuantities = {
  depth: 'Water depth', velocity_east: 'Eastward velocity', velocity_north: 'Northward velocity',
}

function readSummaryLayout(region, reveal = true) {
  return region.evaluate(async (scroll, reveal) => {
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
    if (reveal) scroll.closest('section').scrollIntoView({ block: 'center' })
    const bounds = scroll.getBoundingClientRect()
    const viewport = document.documentElement.clientWidth
    const left = Math.max(bounds.left + scroll.clientLeft, 0)
    const right = Math.min(left + scroll.clientWidth, viewport)
    const top = Math.max(bounds.top, 0)
    const bottom = Math.min(bounds.top + scroll.clientHeight, window.innerHeight)
    const rows = [...scroll.querySelectorAll('tr')].map(row => [...row.cells].map(cell => {
      const range = document.createRange()
      const words = []
      const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT)
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        for (const match of node.textContent.matchAll(/\S+/g)) {
          range.setStart(node, match.index)
          range.setEnd(node, match.index + match[0].length)
          words.push([...range.getClientRects()].filter(rect => rect.width && rect.height))
        }
      }
      const textRects = words.flat()
      const visible = textRects.length > 0 && textRects.every(rect => {
        if (rect.left < left || rect.right > right || rect.top < top || rect.bottom > bottom) return false
        const midY = (rect.top + rect.bottom) / 2
        return [rect.left + 1, (rect.left + rect.right) / 2, rect.right - 1].every(x =>
          cell.contains(document.elementFromPoint(x, midY)))
      })
      return {
        text: cell.innerText, visible, lines: new Set(textRects.map(rect => rect.top)).size,
        unbrokenWords: words.every(rects => rects.length === 1),
      }
    }))
    return {
      viewport, windowWidth: window.innerWidth, pageWidth: document.documentElement.scrollWidth,
      pageX: window.scrollX, pageY: window.scrollY,
      visible: { left, right, top, bottom },
      scrollLeft: scroll.scrollLeft, maxScroll: scroll.scrollWidth - scroll.clientWidth, rows,
    }
  }, reveal)
}

export async function checkSummaryLayouts(page, saved, capture) {
  const region = page.getByRole('region', { name: 'CLI comparison statistics', exact: true })
  const table = region.getByRole('table', { name: 'Numerical summary', exact: true })
  const section = page.getByRole('region', { name: 'Numerical summary', exact: true })
  const expected = [summaryColumns, ...saved.variables.map(variable => [
    `${hydraulicQuantities[variable.name]} (${variable.unit})`,
    ...[variable.sample_count, variable.max_absolute_difference, variable.mean_absolute_difference, variable.signed_bias].map(String),
  ])]
  assert.ok(expected.slice(1).some(row => row[4].startsWith('-')), 'The fixture needs a negative signed mean')
  assert.ok(expected.slice(1).some(row => row[4].includes('e-')), 'The fixture needs a scientific-notation mean')
  await table.getByRole('columnheader', { name: 'Mean B − A', exact: true }).waitFor()
  assert.deepEqual(await table.getByRole('rowheader').allInnerTexts(), expected.slice(1).map(row => row[0]))
  const failures = []
  const layouts = []
  const original = page.viewportSize()
  try {
    for (const width of [1440, 390, 320]) {
      await page.setViewportSize({ width, height: 844 })
      await region.evaluate(element => { element.scrollLeft = 0 })
      const start = await readSummaryLayout(region)
      const positions = [['start', start, width === 1440 ? [0, 1, 2, 3, 4] : [0, 1]]]
      await capture?.(`${width}-start`, section, start)
      if (width !== 1440) {
        for (const column of [2, 3]) {
          await region.evaluate((element, index) => {
            const cells = element.querySelector('thead tr').cells
            const delta = cells[index].getBoundingClientRect().left - cells[0].getBoundingClientRect().right
            element.scrollLeft += delta
          }, column)
          const middle = await readSummaryLayout(region)
          positions.push([summaryColumns[column], middle, [0, column]])
          await capture?.(`${width}-${column === 2 ? 'maximum' : 'mean-absolute'}`, section, middle)
        }
        await region.evaluate(element => { element.scrollLeft = 0 })
        await region.focus()
        await page.keyboard.press('Shift+Tab')
        assert.ok(!await region.evaluate(element => element === document.activeElement))
        await page.keyboard.press('Tab')
        assert.ok(await region.evaluate(element => element === document.activeElement))
        const keyboardStart = await readSummaryLayout(region)
        assert.equal(keyboardStart.scrollLeft, 0)
        for (let press = 0; press < Math.ceil(start.maxScroll / 40) + 2; press++) {
          await page.keyboard.press('ArrowRight', { delay: 80 })
        }
        await page.waitForFunction(() => {
          const element = document.querySelector('.comparison-summary')
          return element.scrollLeft === element.scrollWidth - element.clientWidth
        })
        assert.ok(await region.evaluate(element => element === document.activeElement))
        const end = await readSummaryLayout(region, false)
        assert.equal(end.pageY, keyboardStart.pageY, `${width}px keyboard scrolling moved the page`)
        positions.push(['keyboard end', end, [0, 4]])
        await capture?.(`${width}-keyboard-end`, section, end)
      }
      for (const [position, layout, columns] of positions) {
        const context = `${width}px ${position}`
        assert.equal(layout.windowWidth, width)
        assert.equal(layout.pageWidth, layout.viewport, `${context} page width`)
        assert.equal(layout.pageX, 0, `${context} page horizontal scroll`)
        assert.deepEqual(layout.rows.map(row => row.map(cell => cell.text)), expected, context)
        for (const [rowIndex, row] of layout.rows.entries()) {
          for (const column of columns) {
            const cell = row[column]
            if (!cell.visible) failures.push(`${context} clipped ${summaryColumns[column]}: ${cell.text}`)
            if (column === 0 && !cell.unbrokenWords) failures.push(`${context} broke a quantity word: ${cell.text}`)
            if (rowIndex > 0 && column > 0 && cell.lines !== 1) failures.push(`${context} wrapped: ${cell.text}`)
          }
        }
      }
      assert.equal(start.scrollLeft, 0)
      assert.equal(start.maxScroll > 0, width !== 1440)
      layouts.push({ width, positions: positions.map(([position, layout]) => ({ position, ...layout })) })
    }
  } finally {
    await page.setViewportSize(original)
  }
  assert.deepEqual(failures, [], 'Quantity labels, units and exact numeric values must be readable together')
  return layouts
}
