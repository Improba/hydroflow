import type { components } from '../generated/openapi.ts'
import { message } from '../lang/index.ts'
import type { Study } from '../studio/api.ts'
import { readDecimal } from '../studio/grid.ts'

export type Bed = components['schemas']['InputBedDeclaration']
export type Domain = Study['domain']
export type TerrainGrid = components['schemas']['OutputTerrainGrid']
export type TerrainProvenance = components['schemas']['OutputTerrainProvenance']
export type TerrainQuality = components['schemas']['OutputTerrainQuality']
export type TerrainOptions = components['schemas']['InputTerrainImportOptions']

export type TerrainFacts = {
  grid: TerrainGrid
  horizontal_epsg: number
  vertical_epsg?: number
  provenance: TerrainProvenance[]
  quality: TerrainQuality
  artefact?: string
}

export type TerrainCandidate = { domain: Domain; facts: TerrainFacts }

export const extentFields = ['min_easting_m', 'max_easting_m', 'min_northing_m', 'max_northing_m'] as const

export type Extent = Record<typeof extentFields[number], number>

// The registered-coverage example from docs/contracts/terrain.md.
export const reyranExtent: Extent = {
  min_easting_m: 1003989.75, min_northing_m: 6274400.25,
  max_easting_m: 1004019.75, max_northing_m: 6274430.25,
}

export function terrainExtent(grid: TerrainGrid): Extent {
  const { columns, rows, cell_width_m: dx, cell_height_m: dy, origin_easting_m: x, origin_northing_m: y } = grid
  const centre = grid.pixel_registration === 'cell_centre'
  const west = x - (centre ? dx / 2 : 0)
  const south = grid.origin_corner === 'north_west'
    ? y + (centre ? dy / 2 : 0) - rows * dy
    : y - (centre ? dy / 2 : 0)
  return { min_easting_m: west, max_easting_m: west + columns * dx,
    min_northing_m: south, max_northing_m: south + rows * dy }
}

const typed = (values: FormData, key: string) => readDecimal(String(values.get(key) ?? ''))

/** A size of cells, or how many to group along each side. */
export function readSize(values: FormData, key: 'cell_size_m' | 'block_size') {
  const size = typed(values, key)
  const whole = key === 'block_size'
  if (size > 0 && Number.isFinite(size) && (!whole || Number.isInteger(size))) return size
  throw new Error(message(({ terrain: { errors } }) => whole ? errors.group : errors.cell))
}

export function readExtent(values: FormData): Extent {
  const coordinate = (key: keyof Extent) => typed(values, key)
  const west = coordinate('min_easting_m')
  const east = coordinate('max_easting_m')
  const south = coordinate('min_northing_m')
  const north = coordinate('max_northing_m')
  if (![west, east, south, north].every(Number.isFinite) || west >= east || south >= north) {
    throw new Error(message(texts => texts.terrain.errors.bounds))
  }
  return { min_easting_m: west, max_easting_m: east, min_northing_m: south, max_northing_m: north }
}

export function bedText(bed?: Bed): string {
  return bed?.kind === 'bathymetry' ? bed.source : bed?.description ?? ''
}

export function readBed(kind: Bed['kind'], text: string): Bed {
  const label = text.trim()
  const chars = Array.from(text)
  const control = chars.some(char => char.charCodeAt(0) < 32 || char.charCodeAt(0) === 127)
  if (!label || Array.from(label).length > 160 || control) {
    throw new Error(message(texts => texts.terrain.errors.bed))
  }
  return kind === 'bathymetry' ? { kind, source: label } : { kind, description: label }
}

export function studyTerrainFacts(domain: Domain): TerrainFacts {
  const { grid, terrain, terrain_metadata: metadata, vertical_datum: datum } = domain
  let min = Infinity
  let max = -Infinity
  const elevations = terrain.kind === 'grid' ? terrain.elevation_m : [terrain.elevation_m]
  for (const elevation of elevations) {
    min = Math.min(elevation, min)
    max = Math.max(elevation, max)
  }
  return {
    grid,
    horizontal_epsg: domain.projected_crs.epsg,
    vertical_epsg: datum.kind === 'epsg' ? datum.epsg : undefined,
    provenance: metadata?.provenance ?? [],
    artefact: metadata?.artefact_sha256,
    quality: { valid_cells: grid.rows * grid.columns, missing_cells: 0, rows_with_missing_cells: 0,
      ...(Number.isFinite(min) && Number.isFinite(max) ? { min_elevation_m: min, max_elevation_m: max } : {}) },
  }
}

export function replaceTerrain(study: Study, domain: Domain): Study {
  const { columns, rows } = domain.grid
  const size = columns * rows
  const wall = (edge: Study['conditions']['boundaries'][number]['edge'], count: number) => ({
    edge, start_index: 0, end_index_exclusive: count, condition: { kind: 'wall' as const },
  })
  const { numerics } = study
  return {
    ...study,
    domain: { ...domain, probes: [], sections: [] },
    conditions: {
      ...study.conditions,
      boundaries: [wall('north', columns), wall('east', rows), wall('south', columns), wall('west', rows)],
      ...(study.model === 'swe_2d' ? { initial: {
        depth_m: new Array<number>(size).fill(0),
        qx_m2_s: new Array<number>(size).fill(0),
        qy_m2_s: new Array<number>(size).fill(0),
      } } : {}),
    },
    numerics: 'manning' in numerics && numerics.manning
      ? { ...numerics, manning: { default: numerics.manning.default, zones: [], zone_ids: [] } }
      : numerics,
  }
}
