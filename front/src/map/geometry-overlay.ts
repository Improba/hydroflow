import type { components } from '../generated/openapi.ts'

export interface MapBounds {
  west: number
  east: number
  south: number
  north: number
}

export interface MapGeometry {
  domain: MapBounds
  probes: readonly components['schemas']['InputProbe'][]
  sections: readonly components['schemas']['InputSection'][]
}

type XY = [x: number, y: number]
type Project = (x: number, y: number) => XY
const outline = '#17242b'
const domainColour = '#f6f7ed'
const previewColour = '#f7d783'
const probeColour = '#a4f5d8'
const sectionColour = '#a8ddff'

export function paintGeometry(
  context: CanvasRenderingContext2D,
  geometry: MapGeometry | undefined,
  preview: MapBounds | null | undefined,
  project: Project,
  subdivisions = 1,
) {
  function path(vertices: [XY, ...XY[]]) {
    context.beginPath()
    const [first, ...rest] = vertices
    context.moveTo(...project(...first))
    let previous = first
    for (const vertex of rest) {
      for (let step = 1; step <= subdivisions; step++) {
        const t = step / subdivisions
        context.lineTo(...project(previous[0] + (vertex[0] - previous[0]) * t, previous[1] + (vertex[1] - previous[1]) * t))
      }
      previous = vertex
    }
  }

  function stroke(colour: string, width: number, dashed = false) {
    context.setLineDash([])
    context.strokeStyle = outline
    context.lineWidth = width + 2
    context.stroke()
    context.setLineDash(dashed ? [7, 5] : [])
    context.strokeStyle = colour
    context.lineWidth = width
    context.stroke()
    context.setLineDash([])
  }

  function rectangle({ west, east, south, north }: MapBounds) {
    path([[west, north], [east, north], [east, south], [west, south], [west, north]])
  }

  function dot([x, y]: XY, size: number, colour: string, square = false) {
    context.beginPath()
    if (square) context.rect(x - size, y - size, 2 * size, 2 * size)
    else context.arc(x, y, size, 0, 2 * Math.PI)
    context.fillStyle = colour
    context.fill()
    context.strokeStyle = outline
    context.lineWidth = 2
    context.stroke()
  }

  const labels: { name: string; anchor: XY; colour: string }[] = []
  function label(name: string, anchor: XY, colour: string) {
    labels.push({ name, anchor, colour })
  }

  function paintLabels() {
    // All coordinates are CSS pixels. Reserve marker centres, then try nearby slots.
    const scale = context.getTransform()
    const width = context.canvas.width / scale.a
    const height = context.canvas.height / scale.d
    const blocked = labels.map(({ anchor: [x, y] }) => [x - 6, y - 6, x + 6, y + 6] as const)
    context.font = '600 12px system-ui, sans-serif'
    context.lineWidth = 3
    context.strokeStyle = outline
    for (const { name, anchor: [x, y], colour } of labels) {
      if (!(x >= 0 && x < width && y >= 0 && y < height)) continue
      const length = Math.min(160, context.measureText(name).width)
      const position = labelSlot(x, y, length, width, height, blocked)
      if (!position) continue
      const [left, baseline] = position
      blocked.push([left - 4, baseline - 14, left + length + 4, baseline + 5])
      context.strokeText(name, left, baseline, 160)
      context.fillStyle = colour
      context.fillText(name, left, baseline, 160)
    }
  }

  context.save()
  context.lineJoin = 'round'
  if (geometry) {
    const { west, east, south, north } = geometry.domain
    if (subdivisions === 1) {
      // On a flat map the line leaves a pixel free around the ground, whose drawing can spread that far when it is
      // scaled to the screen. So it covers no cell at any zoom.
      const [[left, top], [right, bottom]] = [project(west, north), project(east, south)]
      const [x, y] = [Math.floor(left) - 2.5, Math.floor(top) - 2.5]
      context.beginPath()
      context.rect(x, y, Math.ceil(right) + 2.5 - x, Math.ceil(bottom) + 2.5 - y)
    } else rectangle(geometry.domain)
    stroke(domainColour, 1, true)
  }
  if (preview) {
    rectangle(preview)
    context.fillStyle = 'rgba(249, 216, 131, .13)'
    context.fill()
    stroke(previewColour, 2, true)
  }
  for (const { id, start, end } of geometry?.sections ?? []) {
    path([[start.easting_m, start.northing_m], [end.easting_m, end.northing_m]])
    stroke(sectionColour, 2)
    dot(project(start.easting_m, start.northing_m), 3, sectionColour)
    dot(project(end.easting_m, end.northing_m), 3, sectionColour, true)
    label(id, project((start.easting_m + end.easting_m) / 2, (start.northing_m + end.northing_m) / 2), sectionColour)
  }
  for (const { id, point } of geometry?.probes ?? []) {
    const centre = project(point.easting_m, point.northing_m)
    dot(centre, 5, probeColour)
    label(id, centre, probeColour)
  }
  paintLabels()
  context.restore()
}

export function labelSlot(x: number, y: number, length: number, width: number, height: number,
  blocked: (readonly [number, number, number, number])[]): XY | null {
  for (const offset of [-9, 21, -30, 42, -51, 63]) {
    const baseline = y + offset
    for (const left of [x + 9, x - 9 - length, x - length / 2]) {
      if (left < 4 || left + length + 4 > width || baseline < 14 || baseline + 5 > height) continue
      if (blocked.every(([x0, y0, x1, y1]) =>
        left - 3 >= x1 || left + length + 3 <= x0 || baseline - 13 >= y1 || baseline + 4 <= y0)) {
        return [left, baseline]
      }
    }
  }
  // Keep the marker and the complete named selector when no text slot is free.
  return null
}
