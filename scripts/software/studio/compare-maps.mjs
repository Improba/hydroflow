import assert from 'node:assert/strict'
import { archivedField, probes } from './compare-fixtures.mjs'

const paneIds = ['comparison-map-a', 'comparison-map-b', 'comparison-difference-map']
export const timeline = page => page.getByRole('slider', { name: 'Saved time', exact: true })
export const probePicker = page => page.getByLabel('Probe', { exact: true })
export const probePanel = page => page.getByTestId('comparison-probe')

export function mapPane(page, name, frame) {
  return page.locator(`[data-testid="${name}"]${frame === undefined ? '' : `[data-frame="${frame}"]`}`)
}

export async function paintedMap(page, name, frame) {
  const map = mapPane(page, name, frame).locator('.studio-map[data-painted="true"][data-view="plan"]')
  await map.waitFor()
  await map.locator('canvas[data-renderer="canvas"]').waitFor()
  return map
}

function cellPosition(width, height, grid, column, row) {
  const cell = 0.88 * Math.min(width / grid.columns, height / grid.rows)
  return {
    x: width / 2 + (column + 0.5 - grid.columns / 2) * cell,
    y: height / 2 + (row + 0.5 - grid.rows / 2) * cell,
  }
}

export async function clickMapCell(page, fixture, name, frame, column, row) {
  const map = await paintedMap(page, name, frame)
  const canvas = map.locator('canvas[data-renderer="canvas"]')
  const { width, height } = await canvas.boundingBox()
  await canvas.click({ position: cellPosition(width, height, fixture.study.domain.grid, column, row) })
  await page.getByText(`Cell ${column + 1}, ${row + 1}`, { exact: true }).waitFor()
}

async function displayedValue(output, value) {
  const text = `${value} m`
  await output.filter({ hasText: new RegExp('^\\s*' + text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\s*$') }).waitFor()
  assert.equal((await output.innerText()).trim(), text)
  return text
}

async function checkSignedPaint(map, grid, frameA, frameB) {
  const canvas = map.locator('canvas[data-renderer="canvas"]')
  const { width, height } = await canvas.boundingBox()
  // The chosen centres avoid both probe pins and the selected cell marker.
  const positions = [[3, 4], [5, 4], [20, 4]]
  const points = positions.map(([column, row]) => cellPosition(width, height, grid, column, row))
  const pixels = await canvas.evaluate((element, samples) => {
    const context = element.getContext('2d')
    return samples.map(({ x, y }) => {
      const col = Math.floor(x * element.width / element.clientWidth)
      const row = Math.floor(y * element.height / element.clientHeight)
      return Array.from(context.getImageData(col, row, 1, 1).data).slice(0, 3)
    })
  }, points)
  // Same colour tolerance as the Study Plan check. Colours are painted at 95% opacity over the bed.
  const palette = [[193, 135, 181], [231, 229, 212], [103, 200, 192]]
  return positions.map(([column, row], i) => {
    const cell = row * grid.columns + column
    const difference = frameB.samples[cell] - frameA.samples[cell]
    const sign = Math.sign(difference)
    const rgb = pixels[i]
    const expected = palette[sign + 1]
    assert.ok(expected.every((channel, component) => Math.abs(channel - rgb[component]) <= 18),
      `Unexpected signed map colour at cell ${column + 1}, ${row + 1}: ${rgb}, B minus A = ${difference}`)
    return { cell, difference, sign, rgb }
  })
}

export async function checkSharedFrames(page, left, right, capture) {
  const grid = left.study.domain.grid
  const { row, column } = probes.clear
  const cell = row * grid.columns + column
  const slider = timeline(page)
  const report = []
  assert.equal(await slider.count(), 1)
  await probePicker(page).selectOption(probes.clear.id)
  await slider.press('Home')
  for (let frame = 0; frame < left.frame_count; frame++) {
    await Promise.all(paneIds.map(name => paintedMap(page, name, frame)))
    const differenceMap = await paintedMap(page, paneIds[2], frame)
    const elapsed = frame * left.period_s
    assert.equal(await slider.inputValue(), String(frame))
    assert.equal(await slider.getAttribute('aria-valuetext'),
      `${elapsed} seconds, frame ${frame + 1} of ${left.frame_count}`)
    const [frameA, frameB] = await Promise.all([left, right].map(run => archivedField(run, 'depth', frame)))
    if (frame === 0) await clickMapCell(page, left, paneIds[0], frame, column, row)
    const a = frameA.samples[cell]
    const b = frameB.samples[cell]
    const difference = b - a
    const values = {
      a: await displayedValue(page.getByTestId('comparison-cell-a'), a),
      b: await displayedValue(page.getByTestId('comparison-cell-b'), b),
      difference: await displayedValue(page.getByTestId('comparison-cell-difference'), difference),
      plot: await displayedValue(page.getByTestId('comparison-probe-difference')
        .locator(`.chart-selected[data-frame="${frame}"] dd`), difference),
    }
    const colours = await checkSignedPaint(differenceMap, grid, frameA, frameB)
    if (frame === 0) {
      assert.deepEqual(colours.map(({ sign }) => sign), [1, -1, 0])
      await capture('shared-initial')
    }
    if (frame === left.frame_count - 1) await capture('shared-final')
    report.push({ frame, elapsed, frameSha256: [frameA.sha256, frameB.sha256], values, colours })
    if (frame + 1 < left.frame_count) await slider.press('ArrowRight')
  }
  assert.notEqual(report[0].values.plot, report.at(-1).values.plot)

  const chart = page.getByTestId('comparison-probe-difference').locator('.u-over')
  await chart.waitFor()
  const chartBox = await chart.boundingBox()
  // Five evenly spaced times fill the chart. The middle quarter selects the 4 s sample.
  await chart.click({ position: { x: 0.55 * chartBox.width, y: 0.5 * chartBox.height } })
  const middle = 2
  await Promise.all(paneIds.map(name => paintedMap(page, name, middle)))
  assert.equal(await slider.inputValue(), String(middle))
  await capture('shared-plot-selection')

  // A click in B changes the shared readout and exposes the negative difference of the other patch.
  await slider.press('Home')
  const negative = probes.negative
  await clickMapCell(page, right, paneIds[1], 0, negative.column, negative.row)
  const initialA = left.study.conditions.initial.depth_m[negative.row * grid.columns + negative.column]
  const initialB = right.study.conditions.initial.depth_m[negative.row * grid.columns + negative.column]
  await displayedValue(page.getByTestId('comparison-cell-difference'), initialB - initialA)
  await capture('negative-cell')
  return report
}
