import assert from 'node:assert/strict'

// Sample the actual browser composite, including any WebGL layers.
// The 30 x 12 fixture has 10 m square cells, north-first rows and dry depth 1e-6.
// The default Plan fits the two axes inside 88% of the viewport.
const colours = [[167, 236, 210], [86, 213, 199], [37, 141, 186], [46, 96, 169]]

function band(rgb) {
  // The field is drawn at 95% opacity over terrain. The remaining tint and
  // byte rounding are smaller than the gap between adjacent classes.
  return colours.findIndex(c => c.every((value, i) => Math.abs(value - rgb[i]) <= 18))
}

function compare(samples, depths) {
  assert.equal(samples.length, 360)
  const counts = [0, 0, 0, 0, 0]
  const errors = []
  for (const [i, rgb] of samples.entries()) {
    // The marker at the selected centre obscures a pixel on the chosen cell.
    if (i === 164) continue
    const depth = depths.readDoubleLE(i * 8)
    assert.ok(Number.isFinite(depth))
    const expected = depth <= 1e-6 ? -1 : depth < 0.25 ? 0 : depth < 1 ? 1 : depth < 3 ? 2 : 3
    if (band(rgb) !== expected) errors.push({ i, depth, expected, rgb })
    counts[expected + 1]++
  }
  assert.equal(errors.length, 0, `${errors.length} incorrect map colours: ` + JSON.stringify(errors.slice(0, 4)))
  return counts
}

export async function paintedDepths(page, depths, relief = false) {
  const png = await page.locator('.studio-map').screenshot()
  const pixels = await page.evaluate(async data => {
    const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0))
    const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }))
    const { width, height } = bitmap
    const ctx = new OffscreenCanvas(width, height).getContext('2d')
    ctx.drawImage(bitmap, 0, 0)
    bitmap.close()
    const image = ctx.getImageData(0, 0, width, height).data
    function rgb(x, y) {
      const i = 4 * (Math.floor(y) * width + Math.floor(x))
      return Array.from(image.slice(i, i + 3))
    }
    const size = 0.88 * Math.min(width / 30, height / 12)
    return {
      plan: Array.from({ length: 360 }, (_, i) =>
        rgb(width / 2 + (i % 30 - 14.5) * size, height / 2 + (Math.floor(i / 30) - 5.5) * size)),
      interior: Array.from({ length: 50 * 30 }, (_, i) =>
        rgb(width * (0.1 + (i % 50) * 0.016), height * (0.18 + Math.floor(i / 50) * 0.02))),
    }
  }, png.toString('base64'))
  if (relief) {
    // Oblique projection changes pixel locations. Check for both water and land
    // inside the scene away from the legend. Probe registration is tested separately.
    const wet = pixels.interior.filter(colour => band(colour) >= 0).length
    assert.ok(wet > 10 && wet < pixels.interior.length / 2, 'Missing or implausible Relief footprint')
    return { wet }
  }
  const blank = Array(360).fill([116, 135, 117])
  assert.throws(() => compare(blank, depths), /incorrect map colours/)
  assert.throws(() => compare(Array(360).fill(colours[2]), depths), /incorrect map colours/)
  return { dryAndDepthBands: compare(pixels.plan, depths) }
}
