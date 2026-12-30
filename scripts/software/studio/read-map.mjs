import assert from 'node:assert/strict'
import { exactish, savedFrame, sha } from './read-export.mjs'

export const quantities = page => page.getByRole('combobox', { name: 'Map quantity' })
export const timeline = page => page.getByRole('slider', { name: 'Saved time', exact: true })
export const button = (page, name) => page.getByRole('button', { name, exact: true })

export async function painted(page, renderer, view = 'plan') {
  const map = page.locator(`.studio-map[data-painted="true"][data-view="${view}"]`)
  await map.locator(`[data-renderer="${renderer}"]`).waitFor()
  await page.locator('.map-notice').waitFor({ state: 'hidden' })
  return map
}

export async function selectedFrame(page, fixture, frame) {
  const { period_s: period, frame_count: count } = fixture.archive
  assert.equal(await timeline(page).inputValue(), String(frame))
  assert.equal(await timeline(page).getAttribute('aria-valuetext'), `${frame * period} seconds, frame ${frame + 1} of ${count}`)
}

function planScale({ width, height }, grid) {
  return 0.88 * Math.min(width / (grid.columns * grid.cell_width_m), height / (grid.rows * grid.cell_height_m))
}

function cellPixel(viewport, grid, column, row) {
  const { width, height } = viewport
  const metres = planScale(viewport, grid)
  return {
    x: width / 2 + (column + 0.5 - grid.columns / 2) * grid.cell_width_m * metres,
    y: height / 2 + (row + 0.5 - grid.rows / 2) * grid.cell_height_m * metres,
  }
}

export async function clickCell(page, fixture, renderer, column, row) {
  const map = await painted(page, renderer)
  await map.click({ position: cellPixel(await map.boundingBox(), fixture.study.domain.grid, column, row) })
}

export async function shownCell(page, column, row, expected, unit) {
  const reading = page.getByRole('region', { name: 'Selected grid cell' })
  await reading.getByText(`Cell ${column + 1}, ${row + 1}`, { exact: true }).waitFor()
  const value = reading.locator('.cell-value')
  if (typeof expected === 'number') {
    const text = await value.innerText()
    assert.ok(text.endsWith(' ' + unit), 'Unexpected cell units: ' + text)
    exactish(Number(text.slice(0, -unit.length).replaceAll(',', '').trim()), expected, 'Visible map cell', 5e-6)
    return text
  }
  await reading.getByText(expected, { exact: true }).waitFor()
  return value.innerText()
}

// Fixed bands and colours of the displayed SI legends. The independent grid
// values come from the downloaded archive, not from either map implementation.
const legends = {
  depth: { title: 'Water depth (m)', breaks: [0.25, 1, 3], colours: ['a7ecd2', '56d5c7', '258dba', '2e60a9'] },
  speed: { title: 'Speed (m/s)', breaks: [0.5, 1.5, 3], colours: ['ead9fa', 'bc98e5', '9062c6', '673b9b'] },
  extent: { title: 'Inundation extent', breaks: [], colours: ['62d8ef'] },
}

function paletteColour(hex) {
  return [0, 2, 4].map(start => parseInt(hex.slice(start, start + 2), 16))
}

function closeColour(a, b, delta) {
  return a.every((channel, i) => Math.abs(channel - b[i]) <= delta)
}

const missingColours = ['c5956d', '644f4a'].map(paletteColour)

async function mapPixels(page, map, options) {
  // Measure the browser composite without the floating controls. The evidence
  // screenshots of the same views keep all controls and legend entries.
  const png = await map.screenshot({
    style: '.studio-map-legend,.studio-map-view,.studio-map-north,.studio-basemap {visibility:hidden}',
  })
  return page.evaluate(async ({ base64, grid, exclusion }) => {
    const bytes = Uint8Array.from(atob(base64), char => char.charCodeAt(0))
    const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }))
    const { width, height } = bitmap
    const context = new OffscreenCanvas(width, height).getContext('2d')
    context.drawImage(bitmap, 0, 0)
    bitmap.close()
    const rgba = context.getImageData(0, 0, width, height).data
    if (exclusion) {
      const { stripe, area, field } = exclusion
      const stripeBounds = { left: width, top: height, right: -1, bottom: -1 }
      const verticalRuns = new Uint16Array(width)
      const previousRow = new Uint8Array(width)
      let horizontalRuns = 0
      let fieldPixels = 0
      let stripePixels = 0
      for (let y = 0; y < height; y++) {
        let runs = 0
        let previousPixel = false
        for (let x = 0; x < width; x++) {
          const offset = (y * width + x) * 4
          const yellow = stripe.every((channel, i) => Math.abs(rgba[offset + i] - channel) <= 16)
          if (yellow) {
            if (!previousPixel) runs++
            if (!previousRow[x]) verticalRuns[x]++
            stripePixels++
            stripeBounds.left = Math.min(stripeBounds.left, x)
            stripeBounds.top = Math.min(stripeBounds.top, y)
            stripeBounds.right = Math.max(stripeBounds.right, x)
            stripeBounds.bottom = Math.max(stripeBounds.bottom, y)
          }
          if (field && field.every((channel, i) => Math.abs(rgba[offset + i] - channel) <= 18)) {
            const dx = x + 0.5 - area.x
            const dy = y + 0.5 - area.y
            const { east, south, determinant } = area
            const column = (south[1] * dx - south[0] * dy) / determinant
            const row = (east[0] * dy - east[1] * dx) / determinant
            if (Math.abs(column) < 0.42 && Math.abs(row) < 0.42) fieldPixels++
          }
          previousPixel = yellow
          previousRow[x] = yellow
        }
        horizontalRuns = Math.max(horizontalRuns, runs)
      }
      return { stripePixels, stripeBounds, fieldPixels, stripeRuns: Math.max(horizontalRuns, ...verticalRuns) }
    }
    const dx = grid.cell_width_m
    const dy = grid.cell_height_m
    const scale = 0.88 * Math.min(width / (grid.columns * dx), height / (grid.rows * dy))
    return Array.from({ length: grid.rows * grid.columns }, (_, cell) => {
      const x = Math.floor(width / 2 + (cell % grid.columns + 0.5 - grid.columns / 2) * dx * scale)
      const y = Math.floor(height / 2 + (Math.floor(cell / grid.columns) + 0.5 - grid.rows / 2) * dy * scale)
      const offset = (y * width + x) * 4
      return Array.from(rgba.slice(offset, offset + 3))
    })
  }, { base64: png.toString('base64'), ...options })
}

function planPixels(page, map, grid) {
  return mapPixels(page, map, { grid })
}

const exclusionStripe = paletteColour('fff19a')

function projectCell(viewport, grid, elevations, cell, view) {
  const { columns, rows, cell_width_m: dx, cell_height_m: dy } = grid
  const column = cell % columns
  const row = Math.floor(cell / columns)
  if (view === 'plan') {
    const scale = planScale(viewport, grid)
    return { ...cellPixel(viewport, grid, column, row), east: [dx * scale, 0], south: [0, dy * scale] }
  }

  // Orthographic projection for the initial Relief pose, using archived terrain
  // and a fixed view direction. No renderer geometry or DOM marker is consulted.
  const minimum = Math.min(...elevations)
  const range = Math.max(...elevations) - minimum
  const unit = vector => vector.map(value => value / Math.hypot(...vector))
  const right = unit([1, 0.81, 0])
  const down = unit([0.88 * 0.81, -0.88, -(1 + 0.81 ** 2)])
  const enclosingSpan = basis => basis.reduce((span, value, axis) =>
    span + Math.abs(value) * [columns * dx, rows * dy, range][axis], 0)
  const { width, height } = viewport
  const scale = 0.88 * Math.min(width / enclosingSpan(right), height / enclosingSpan(down))
  const position = [(column + 0.5 - columns / 2) * dx, (rows / 2 - row - 0.5) * dy,
    elevations[cell] - minimum - range / 2]
  const projected = basis => scale * basis.reduce((offset, value, axis) => offset + value * position[axis], 0)
  return {
    x: width / 2 + projected(right), y: height / 2 + projected(down),
    east: [right[0] * dx * scale, down[0] * dx * scale],
    south: [-right[1] * dy * scale, -down[1] * dy * scale],
  }
}

async function checkExclusionPaint(page, map, fixture, frame, quantity, view) {
  const { grid, terrain, exclusion_mask: mask } = fixture.study.domain
  assert.equal(mask.registration.kind, 'registered')
  const excluded = mask.excluded.flatMap((value, i) => value ? [i] : [])
  assert.deepEqual(excluded, [5 * grid.columns + 6])
  const [cell] = excluded
  const { arrays } = fixture.fields.data
  assert.ok(arrays.depth[frame][cell] > fixture.study.numerics.dry_depth, 'The excluded witness must be wet')
  const { breaks, colours, title } = legends[quantity]
  const legend = map.locator('.studio-map-legend')
  await legend.getByText(title, { exact: true }).waitFor()
  const applicability = legend.getByTestId('map-applicability')
  await applicability.waitFor()
  assert.equal(await applicability.innerText(), 'Registered exclusion')
  assert.equal(await applicability.getAttribute('data-status'), 'registered')
  const value = savedFrame(arrays, quantity, frame)[cell]
  const field = paletteColour(colours[breaks.filter(limit => value >= limit).length])
  const area = projectCell(await map.boundingBox(), grid, terrain.elevation_m, cell, view)
  const { x, y, east, south } = area
  area.determinant = east[0] * south[1] - east[1] * south[0]
  const sample = await mapPixels(page, map, { exclusion: { stripe: exclusionStripe, area, field } })
  const message = `${view} ${quantity}, excluded cell ${cell}: ${JSON.stringify(sample)}`
  assert.ok(sample.stripeRuns >= 2, 'Expected repeated exclusion stripes in ' + message)
  assert.ok(sample.fieldPixels > 0, 'Expected visible field colour in hatch gaps: ' + message)
  // Allow for subpixel raster edges and the local terrain slope in Relief.
  const halfX = (Math.abs(east[0]) + Math.abs(south[0])) / 2 + 3
  const halfY = (Math.abs(east[1]) + Math.abs(south[1])) / 2 + 3
  const { left, top, right, bottom } = sample.stripeBounds
  assert.ok(left >= x - halfX && right <= x + halfX && top >= y - halfY && bottom <= y + halfY,
    'Exclusion stripes outside the registered cell: ' + message)
  return sample
}

export async function checkUnverifiedMask(page, map, wording) {
  const legend = map.locator('.studio-map-legend').getByTestId('map-applicability')
  await legend.waitFor()
  assert.equal(await legend.getAttribute('data-status'), 'unverified')
  assert.match(await legend.innerText(), wording)
  const sample = await mapPixels(page, map, { exclusion: { stripe: exclusionStripe } })
  assert.equal(sample.stripePixels, 0, 'Unverified registration must not paint an exclusion stripe')
  return await legend.innerText()
}

export async function checkRegisteredPaint({ page, renderer, capture }, fixture) {
  await button(page, 'Next saved frame').click()
  const frame = 1
  await selectedFrame(page, fixture, frame)
  const result = {}
  for (const [mode, quantity] of [['Plan', 'depth'], ['Relief', 'depth'], ['Relief', 'speed'], ['Plan', 'speed']]) {
    await button(page, mode).click()
    await quantities(page).selectOption(quantity)
    const view = renderer === 'canvas' ? 'plan' : mode.toLowerCase()
    const map = await painted(page, renderer, view)
    const label = mode.toLowerCase() + '-' + quantity
    result[label] = await checkExclusionPaint(page, map, fixture, frame, quantity, view)
    await capture('exclusion-' + label)
  }
  await quantities(page).selectOption('depth')
  await timeline(page).press('Home')
  await selectedFrame(page, fixture, 0)
  await painted(page, renderer)
  return result
}

function comparePixels(legend, pixels, ground, expected, quantity) {
  const { breaks, colours } = legend
  const palette = colours.map(paletteColour)
  const counts = { dry: 0, missing: 0, wetBands: palette.map(() => 0) }
  const errors = []
  for (const [i, { value, state }] of expected.entries()) {
    const band = breaks.filter(limit => value >= limit).length
    const ok = state === 1 ? closeColour(pixels[i], ground[i], 4)
      : state === 0 ? missingColours.some(colour => closeColour(pixels[i], colour, 4))
        : closeColour(pixels[i], palette[band], 18)
    if (!ok) errors.push({ cell: i, value, state, pixel: pixels[i], terrain: ground[i], band })
    if (state === 1) counts.dry++
    else if (state === 0) counts.missing++
    else counts.wetBands[band]++
  }
  assert.equal(errors.length, 0, `${quantity}: ${errors.length} incorrect map pixels: ${JSON.stringify(errors.slice(0, 4))}`)
  return counts
}

export async function checkMissingPaint(page, map, fixture, field) {
  const { grid } = fixture.study.domain
  await map.locator('.studio-map-legend').getByText('Missing', { exact: true }).waitFor()
  const pixels = await planPixels(page, map, grid)
  // Sample an area away from the named observations and the selection marker.
  const colours = [0, 0]
  for (let row = 4; row <= 7; row++) {
    for (let column = 18; column <= 23; column++) {
      const cell = row * grid.columns + column
      assert.equal(fixture.peaks.expected[field][cell].state, 0)
      const hatch = missingColours.findIndex(colour => closeColour(pixels[cell], colour, 4))
      assert.ok(hatch >= 0, field + ' missing hatch at grid cell ' + cell + ': ' + pixels[cell])
      colours[hatch]++
    }
  }
  assert.ok(colours.every(count => count > 0), 'Both missing-cell stripe colours must be visible')
  return colours
}

export async function checkMapPaint(ctx, fixture) {
  const { page, renderer, capture } = ctx
  const { grid } = fixture.study.domain
  const { arrays } = fixture.fields.data
  await quantities(page).selectOption('terrain')
  const ground = await planPixels(page, await painted(page, renderer), grid)
  await button(page, 'Next saved frame').click()
  await selectedFrame(page, fixture, 1)
  const frame = 1
  const result = {}
  for (const quantity of ['depth', 'speed', 'extent', 'peak_depth', 'peak_speed']) {
    await quantities(page).selectOption(quantity)
    const peak = quantity.startsWith('peak_')
    const field = quantity.replace(/^peak_/, '')
    const legend = legends[field]
    const map = await painted(page, renderer)
    const title = peak ? field === 'depth' ? 'Peak depth (m)' : 'Peak speed (m/s)' : legend.title
    const key = map.locator('.studio-map-legend')
    await key.getByText(title, { exact: true }).waitFor()
    await key.getByText('Dry', { exact: true }).waitFor()
    const expected = peak ? fixture.peaks.expected[field] : savedFrame(arrays, field, frame).map((value, i) => ({
      value, state: arrays.depth[frame][i] > fixture.study.numerics.dry_depth ? 2 : 1,
    }))
    const pixels = await planPixels(page, map, grid)
    const counts = comparePixels(legend, pixels, ground, expected, quantity)
    assert.ok(counts.dry > 0 && counts.wetBands.some(count => count > 0), quantity + ' has no dry/wet witness')
    result[quantity] = { checkedCells: expected.length, counts, sampledPixelsSha256: sha(Buffer.from(pixels.flat())) }
    if (peak) {
      const interval = page.getByTestId('peak-interval')
      assert.match(await interval.innerText(), new RegExp(
        `Sampled every ${fixture.archive.period_s} s · 0 to ${(fixture.archive.frame_count - 1) * fixture.archive.period_s} s`))
    }
    await capture('paint-' + quantity)
  }
  await quantities(page).selectOption('peak_depth')
  // The release wets every cell across the centre rows. Use the dry eastern
  // margin, halfway between the centre and the southern edge.
  const dry = Math.floor(grid.rows * 0.6) * grid.columns + grid.columns - 1
  assert.equal(fixture.peaks.expected.depth[dry].state, 1)
  await clickCell(page, fixture, renderer, dry % grid.columns, Math.floor(dry / grid.columns))
  await page.getByText('All saved samples dry', { exact: true }).waitFor()
  await shownCell(page, dry % grid.columns, Math.floor(dry / grid.columns), fixture.peaks.expected.depth[dry].value, 'm')
  await capture('all-dry-cell')
  return result
}
