import type { components } from '../generated/openapi.ts'
import { learn } from '../lang/index.ts'

export type Study = components['schemas']['InputStudy']
export type Manifest = components['schemas']['OutputRunManifest']
export type FieldName = components['schemas']['InputFieldName']
export type EvidenceDocument = components['schemas']['OutputDocument']
export type Evidence = components['schemas']['OutputDocumentOutput']
export type StudySummary = { id: string; name: string; model: Study['model'] }
export type Example = StudySummary & { description: string }
export type SavedStudy = { id: string; study: Study; resolved_study_sha256: string }
export type Archive = { study: Study; manifest: Manifest; quality: components['schemas']['OutputResultQuality']; frame_count: number; period_s: number }

const api = '/api/v1'
const studio = `${api}/studio`
const archivedStudyNames = new Map<string, string>()

export class ApiError extends Error {
  readonly status: number
  constructor(status: number, message: string) {
    super(message)
    this.status = status
  }
}

export async function request(path: string, signal?: AbortSignal, body?: string, headers?: Record<string, string>) {
  const response = await fetch(path, {
    signal,
    credentials: 'omit',
    ...(body === undefined ? {} : { method: 'POST', headers: { 'Content-Type': 'application/json', ...headers }, body }),
  }).catch((error: unknown) => {
    if (signal?.aborted) throw error
    throw new Error('Check that the local HydroFlow server is running, then try again.')
  })
  if (!response.ok) {
    const detail: unknown = await response.json().catch(() => undefined)
    learn(detail)
    const message = detail && typeof detail === 'object' && 'message' in detail && typeof detail.message === 'string'
      ? detail.message.trim()
      : ''
    throw new ApiError(response.status, message ? `${message} (HTTP ${response.status})`
      : `The local API returned HTTP ${response.status}.`)
  }
  return response
}

export async function json<T>(path: string, signal?: AbortSignal, body?: string): Promise<T> {
  const response = await request(path, signal, body)
  const result = await response.json() as T
  learn(result)
  return result
}

export async function examples(signal: AbortSignal) {
  return (await json<{ examples: Example[] }>(`${studio}/examples`, signal)).examples
}

export async function savedStudies(signal: AbortSignal) {
  return (await json<{ studies: StudySummary[] }>(`${studio}/studies`, signal)).studies
}

export function example(id: string, signal?: AbortSignal) {
  return json<Study>(`${studio}/examples/${encodeURIComponent(id)}`, signal)
}

export function saveStudy(source: string) {
  return json<SavedStudy>(`${studio}/studies`, undefined, source)
}

export function savedStudy(id: string, signal: AbortSignal) {
  return json<SavedStudy>(`${studio}/studies/${encodeURIComponent(id)}`, signal)
}

export async function archive(id: string, signal: AbortSignal) {
  const record = await json<Archive>(`${studio}/runs/${encodeURIComponent(id)}`, signal)
  archivedStudyNames.set(id, record.study.name)
  return record
}

export function archiveStudyName(id: string) {
  return archivedStudyNames.get(id)
}

export async function manifest(id: string, signal: AbortSignal) {
  return (await json<{ manifest: Manifest }>(`${api}/runs/${encodeURIComponent(id)}`, signal)).manifest
}

export function evidence(document: EvidenceDocument, signal: AbortSignal) {
  return json<Evidence>(`${api}/document`, signal, JSON.stringify({ document }))
}

export async function frame(id: string, index: number, field: FieldName, size: number, signal: AbortSignal) {
  const response = await request(`${studio}/runs/${encodeURIComponent(id)}/frames/${index}/${field}`, signal)
  return readFrame(await response.arrayBuffer(), size)
}

export function readFrame(bytes: ArrayBuffer, size: number) {
  if (bytes.byteLength !== size * 8) throw new Error('The saved frame size does not match the study grid.')
  const values = new DataView(bytes)
  return Float64Array.from({ length: size }, (_, i) => values.getFloat64(i * 8, true))
}

export function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : 'The local request failed. Try again.'
}
