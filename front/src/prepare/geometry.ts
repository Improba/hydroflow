import type { components } from '../generated/openapi.ts'
import type { MapCell } from '../map/grid.ts'
import { cellCentre } from '../map/grid.ts'
import type { MapBounds, MapGeometry } from '../map/geometry-overlay.ts'
import type { Study } from '../studio/api.ts'
import { mapGrid } from '../studio/grid.ts'

export type Point = components['schemas']['InputStudyPoint']
export type Probe = components['schemas']['InputProbe']
export type Section = components['schemas']['InputSection']
type Boundary = Study['conditions']['boundaries'][number]
type Grid = Study['domain']['grid']
const oppositeEdge = { north: 'south', south: 'north', west: 'east', east: 'west' } as const

export type CropCells = { left: number; top: number; right: number; bottom: number }
type CropResult = { study: Study; error?: never } | { error: string; study?: never }

function axes(grid: Grid) {
  const rowStep = grid.row_order === 'north_to_south' ? -grid.cell_height_m : grid.cell_height_m
  const centre = grid.pixel_registration === 'cell_centre'
  return {
    west: grid.origin_easting_m - (centre ? grid.cell_width_m / 2 : 0),
    firstRowEdge: grid.origin_northing_m - (centre ? rowStep / 2 : 0),
    rowStep,
  }
}

function northingEdge(grid: Grid, visualRow: number) {
  const { firstRowEdge, rowStep } = axes(grid)
  const storageRow = rowStep < 0 ? visualRow : grid.rows - visualRow
  return firstRowEdge + rowStep * storageRow
}

export function bounds(grid: Grid, cells?: CropCells): MapBounds {
  const { west } = axes(grid)
  return {
    west: west + (cells?.left ?? 0) * grid.cell_width_m,
    east: west + (cells?.right ?? grid.columns) * grid.cell_width_m,
    south: northingEdge(grid, cells?.bottom ?? grid.rows),
    north: northingEdge(grid, cells?.top ?? 0),
  }
}

export function studioGeometry(domain: Study['domain']): MapGeometry {
  return { domain: bounds(domain.grid), probes: domain.probes ?? [], sections: domain.sections ?? [] }
}

export function selection(study: Study, picked: MapCell | null) {
  if (!picked) return null
  const cell = cellCentre(mapGrid(study), picked.row, picked.column)
  return cell && cell.x === picked.x && cell.y === picked.y ? cell : null
}

export function cropBetween(first: MapCell, second: MapCell): CropCells {
  return {
    left: Math.min(first.column, second.column), right: Math.max(first.column, second.column) + 1,
    top: Math.min(first.row, second.row), bottom: Math.max(first.row, second.row) + 1,
  }
}

export function containsPoint(extent: MapBounds, { easting_m: x, northing_m: y }: Point) {
  return x >= extent.west && x <= extent.east && y >= extent.south && y <= extent.north
}

export function observationError(domain: Study['domain'], item: Probe | Section, previousId: string | null) {
  const characters = Array.from(item.id)
  if (!/[^\p{White_Space}]/u.test(item.id) || characters.length > 160 || characters.some(char => {
    const code = char.charCodeAt(0)
    return code < 32 || code === 127
  })) return 'Enter a name of 1 to 160 characters without control characters.'
  const { probes, sections } = domain
  if (item.id !== previousId && (probes?.some(probe => probe.id === item.id) || sections?.some(section => section.id === item.id))) {
    return 'Use a name that is unique across probes and sections.'
  }
  const extent = bounds(domain.grid)
  if ('point' in item) return containsPoint(extent, item.point) ? null : 'Place the probe inside or on the domain boundary.'
  if (!containsPoint(extent, item.start) || !containsPoint(extent, item.end)) {
    return 'Place both section endpoints inside or on the domain boundary.'
  }
  const length = Math.hypot(item.end.easting_m - item.start.easting_m, item.end.northing_m - item.start.northing_m)
  return length > 0 && Number.isFinite(length) ? null : 'Choose distinct endpoints that give the section a finite length.'
}

function cropBoundaries(boundaries: Boundary[], grid: Grid, cells: CropCells, rowStart: number, rowEnd: number) {
  const moved = { north: cells.top !== 0, south: cells.bottom !== grid.rows, west: cells.left !== 0, east: cells.right !== grid.columns }
  const segments: Boundary[] = []
  for (const segment of boundaries) {
    const { edge, condition } = segment
    const alongColumns = edge === 'north' || edge === 'south'
    const wall = condition.kind === 'wall' || (condition.kind === 'hydraulic' && condition.value === 'wall')
    const periodic = condition.kind === 'hydraulic' && typeof condition.value === 'object' && 'periodic' in condition.value
    if ((!wall && moved[edge]) || (periodic && moved[oppositeEdge[edge]])) {
      return { error: `The crop moves the ${edge} boundary or its periodic partner. Keep those edges in place or review their conditions first.` }
    }
    const offset = alongColumns ? cells.left : rowStart
    const limit = alongColumns ? cells.right : rowEnd
    const start = Math.max(offset, segment.start_index)
    const end = Math.min(limit, segment.end_index_exclusive)
    if (start < end) segments.push({ ...segment, start_index: start - offset, end_index_exclusive: end - offset })
    else if (!wall) return { error: `The crop removes an open or prescribed segment on the ${edge} boundary. Widen the crop to keep it.` }
  }
  return { segments }
}

function cropArray(values: number[], grid: Grid, cells: CropCells, rowStart: number, rowEnd: number) {
  if (values.length !== grid.rows * grid.columns) throw new Error('A study array does not cover the current domain.')
  const columns = cells.right - cells.left
  const cropped = new Array<number>(columns * (rowEnd - rowStart))
  for (let row = rowStart; row < rowEnd; row++) {
    for (let column = cells.left; column < cells.right; column++) {
      const value = values[row * grid.columns + column]
      if (value === undefined) throw new Error('A study array contains a missing value in the selected rectangle.')
      cropped[(row - rowStart) * columns + column - cells.left] = value
    }
  }
  return cropped
}

type Refinement = NonNullable<Study['domain']['refinement']>

/** Outlines keep their coordinates. The finer ground is placed by cells, so it is cut and moved with the grid. */
function cropRefinement({ zones, ground }: Refinement, { left, top, right, bottom }: CropCells): Refinement | null {
  if (!ground) return { zones }
  const { first_row, first_column, rows, columns, divisions, elevation_m, provenance } = ground
  const west = Math.max(left, first_column)
  const east = Math.min(right, first_column + columns)
  const north = Math.max(top, first_row)
  const south = Math.min(bottom, first_row + rows)
  if (west >= east || north >= south) return null
  const width = columns * divisions
  if (elevation_m.length !== width * rows * divisions) throw new Error('The finer ground does not cover its cells.')
  const samples: number[] = []
  for (let row = (north - first_row) * divisions; row < (south - first_row) * divisions; row++) {
    const start = row * width
    for (let i = (west - first_column) * divisions; i < (east - first_column) * divisions; i++) {
      samples.push(elevation_m[start + i] as number)
    }
  }
  const clipped = samples.length < elevation_m.length
  return { zones, ground: {
    ...ground, first_row: north - top, first_column: west - left, rows: south - north, columns: east - west,
    elevation_m: samples,
    ...(provenance && clipped ? { provenance: {
      ...provenance, transformations: [...provenance.transformations, 'clip_to_extent'],
    } } : {}),
  } }
}

export function cropStudy(study: Study, cells: CropCells): CropResult {
  const { domain, conditions, numerics } = study
  const { grid, terrain, terrain_metadata: metadata, probes, sections } = domain
  const { left, top, right, bottom } = cells
  if (![left, top, right, bottom].every(Number.isInteger) || left < 0 || top < 0 || right > grid.columns
    || bottom > grid.rows || right <= left || bottom <= top) return { error: 'Choose a rectangle inside the current domain.' }
  if (left === 0 && top === 0 && right === grid.columns && bottom === grid.rows) return { study }
  if (domain.exclusion_mask) {
    return { error: 'The exclusion mask is tied to this grid. Supply a checked mask for the new grid in the full study JSON.' }
  }

  const { rowStep } = axes(grid)
  const rowStart = rowStep < 0 ? top : grid.rows - bottom
  const rowEnd = rowStep < 0 ? bottom : grid.rows - top
  const croppedGrid = {
    ...grid, columns: right - left, rows: bottom - top,
    origin_easting_m: grid.origin_easting_m + left * grid.cell_width_m,
    origin_northing_m: grid.origin_northing_m + rowStart * rowStep,
  }
  const extent = bounds(croppedGrid)
  const excludedProbe = probes?.find(probe => !containsPoint(extent, probe.point))
  if (excludedProbe) return { error: `The crop excludes probe “${excludedProbe.id}”. Widen the crop or move the probe first.` }
  const excludedSection = sections?.find(section => !containsPoint(extent, section.start) || !containsPoint(extent, section.end))
  if (excludedSection) return { error: `The crop excludes an endpoint of section “${excludedSection.id}”. Widen the crop or move the endpoint first.` }
  // A point up to one micrometre outside counts as on the side, as in the study contract.
  const cutZone = domain.refinement?.zones.find(zone => zone.outline.some(([x = NaN, y = NaN]) =>
    !(x >= extent.west - 1e-6 && x <= extent.east + 1e-6 && y >= extent.south - 1e-6 && y <= extent.north + 1e-6)))
  if (cutZone) return { error: `The crop cuts fine zone “${cutZone.id}”. Widen the crop or change the zone first.` }
  const { error, segments } = cropBoundaries(conditions.boundaries, grid, cells, rowStart, rowEnd)
  if (error || !segments) return { error: error ?? 'The crop could not preserve the boundary conditions.' }

  const crop = (values: number[]) => cropArray(values, grid, cells, rowStart, rowEnd)
  try {
    const refinement = domain.refinement && cropRefinement(domain.refinement, cells)
    if (refinement === null) return { error: 'The crop removes the whole finer ground of the zones. Widen the crop to keep it.' }
    const initial = conditions.initial
    const manning = 'manning' in numerics ? numerics.manning : undefined
    // The full import artefact no longer identifies this subset. Keep the bed declaration and source records.
    const croppedMetadata: typeof metadata = metadata ? {
      ...metadata,
      ...(metadata.provenance && { provenance: metadata.provenance.map(source => ({
        ...source, transformations: [...source.transformations, 'clip_to_extent'],
      })) }),
    } : undefined
    if (croppedMetadata) delete croppedMetadata.artefact_sha256
    return { study: {
      ...study,
      domain: {
        ...domain, grid: croppedGrid,
        terrain: terrain.kind === 'grid' ? { ...terrain, elevation_m: crop(terrain.elevation_m) } : terrain,
        ...(croppedMetadata ? { terrain_metadata: croppedMetadata } : {}),
        ...(refinement ? { refinement } : {}),
      },
      conditions: {
        ...conditions, boundaries: segments,
        ...(initial ? { initial: { depth_m: crop(initial.depth_m), qx_m2_s: crop(initial.qx_m2_s), qy_m2_s: crop(initial.qy_m2_s) } } : {}),
      },
      numerics: manning?.zone_ids.length ? { ...numerics, manning: { ...manning, zone_ids: crop(manning.zone_ids) } } : numerics,
    } }
  } catch (failure) {
    return { error: failure instanceof Error ? failure.message : 'The study data could not be cropped.' }
  }
}
