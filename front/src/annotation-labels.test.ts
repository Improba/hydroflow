import assert from 'node:assert/strict'
import { test } from 'node:test'
import { labelSlot, paintGeometry } from './map/geometry-overlay.ts'

test('coincident station and section labels get separate slots or yield to their markers', () => {
  const regions: [number, number, number, number][] = [[95, 95, 105, 105]]
  for (const x of [100, 110, 125, 150]) {
    const pos = labelSlot(x, 100, 110, 400, 200, regions)
    assert.ok(pos)
    const [left, y] = pos
    assert.ok(regions.every(([x0, y0, x1, y1]) =>
      left > x1 || left + 110 < x0 || y - 12 >= y1 || y + 3 <= y0))
    regions.push([left - 4, y - 14, left + 114, y + 5])
  }
  assert.equal(labelSlot(0, 0, 120, 90, 90, []), null)
})

test('the frame of a study stays outside its ground at any zoom', () => {
  for (const size of [2, 40, 900]) {
    let box: number[] = []
    const gaps: number[] = []
    const context = { lineWidth: 1, canvas: {}, getTransform: () => ({}),
      rect(x: number, y: number, width: number, height: number) { box = [-x, -y, x + width - size - 1, y + height - size - 1] },
      stroke() { gaps.push(Math.min(...box) - this.lineWidth / 2) },
    }
    const canvas = new Proxy(context, { get: (own, key) => Reflect.get(own, key) ?? (() => {}) })
    paintGeometry(canvas as unknown as CanvasRenderingContext2D,
      { domain: { west: 0, east: size, south: 0, north: size }, probes: [], sections: [] }, null, (x, y) => [x + 0.3, size - y + 0.3])
    assert.deepEqual(gaps, [1, 2])
  }
})
