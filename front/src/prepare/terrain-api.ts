import type { components } from '../generated/openapi.ts'
import { message } from '../lang/index.ts'
import { json } from '../studio/api.ts'
import type { Bed, Domain, Extent, TerrainCandidate, TerrainFacts, TerrainOptions } from './terrain.ts'

type ImportedTerrain = components['schemas']['OutputTerrainImport']
type ImportReport = components['schemas']['OutputTerrainReport']
type IgnResult = Pick<TerrainFacts, 'horizontal_epsg' | 'vertical_epsg' | 'quality'> & { domain: Domain }

export const fileLimit = 64 * 1024 * 1024
const chunkSize = 512 * 1024
const api = '/api/v1'

function post<T>(path: string, value: unknown, signal: AbortSignal) {
  return json<T>(`${api}/${path}`, signal, JSON.stringify(value))
}

function base64(bytes: Uint8Array) {
  let binary = ''
  for (let offset = 0; offset < bytes.length; offset += 8192) {
    binary += String.fromCharCode(...bytes.subarray(offset, offset + 8192))
  }
  return btoa(binary)
}

export function importFacts(report: ImportReport, artefact: string): TerrainFacts {
  return { ...report, provenance: [report.provenance], artefact }
}

export async function inspectTerrain(file: File, options: TerrainOptions, signal: AbortSignal,
  onProgress: (completed: number) => void) {
  if (!file.size || file.size > fileLimit) throw new Error(message(texts => texts.terrain.errors.size))
  const bytes = new Uint8Array(await file.arrayBuffer())
  signal.throwIfAborted()
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))
  signal.throwIfAborted()
  const input_sha256 = Array.from(digest, byte => byte.toString(16).padStart(2, '0')).join('')
  if (options.expected_sha256 && options.expected_sha256 !== input_sha256) {
    throw new Error(message(texts => texts.terrain.errors.digest))
  }
  let offset = 0
  while (offset < bytes.length) {
    const chunk = bytes.subarray(offset, offset + chunkSize)
    const result = await post<components['schemas']['OutputTerrainUpload']>('terrain/upload-chunk', {
      input_sha256, size_bytes: bytes.length, offset_bytes: offset, data_base64: base64(chunk),
    }, signal)
    if (result.input_sha256 !== input_sha256 || !Number.isInteger(result.received_bytes)
      || result.received_bytes < offset + chunk.length || result.received_bytes > bytes.length) {
      throw new Error(message(texts => texts.terrain.errors.upload))
    }
    offset = result.received_bytes
    onProgress(offset / bytes.length)
  }
  return post<ImportedTerrain>('terrain/import', { input_sha256, options }, signal)
}

export async function importedDomain(input: {
  artefact_sha256: string; bed: Bed; requested_extent?: Extent; block_size: number
}, signal: AbortSignal): Promise<TerrainCandidate> {
  const { domain, report } = await post<{ domain: Domain; report: ImportReport }>('studio/terrain/domain', input, signal)
  return { domain, facts: importFacts(report, input.artefact_sha256) }
}

/** The ground to draw. A cell without a height is not a number. */
export async function terrainMap(input: Parameters<typeof importedDomain>[0], signal: AbortSignal) {
  const { terrain, ...domain } = await post<Domain & { terrain: { elevation_m: (number | null)[] } }>('studio/terrain/map', input, signal)
  return { ...domain, terrain: { kind: 'grid' as const, elevation_m: terrain.elevation_m.map(height => height ?? NaN) } }
}

export async function ignDomain(input: {
  requested_extent: Extent; cell_size_m: number; bed: Bed; allow_network: boolean
}, signal: AbortSignal): Promise<TerrainCandidate> {
  const { domain, quality, horizontal_epsg, vertical_epsg } = await post<IgnResult>('studio/terrain/ign', input, signal)
  const provenance = domain.terrain_metadata?.provenance ?? []
  return { domain, facts: { grid: domain.grid, quality, horizontal_epsg, vertical_epsg, provenance } }
}
