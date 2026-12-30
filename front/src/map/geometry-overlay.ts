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

  function label(name: string, [x, y]: XY, colour: string) {
    context.font = '600 12px system-ui, sans-serif'
    context.lineWidth = 3
    context.strokeStyle = outline
    context.fillStyle = colour
    context.strokeText(name, x + 8, y - 6, 160)
    context.fillText(name, x + 8, y - 6, 160)
  }

  context.save()
  context.lineJoin = 'round'
  if (geometry) {
    rectangle(geometry.domain)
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
  context.restore()
}
