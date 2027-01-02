import type { components } from '../generated/openapi.ts'
import { message } from '../lang/index.ts'
import { json } from './api.ts'
import type { Archive, SavedStudy, Study } from './api.ts'

export type ExportKind = components['schemas']['InputExportKind']
export type ExportReference = components['schemas']['OutputExportReference']

const sha256 = /^[a-f0-9]{64}$/

export function variantNameIssue(name: string, original: string) {
  const clean = name.trim()
  if (!clean) return message(texts => texts.runs.variant.missing)
  const characters = [...clean]
  if (characters.length > 160 || characters.some(character => character <= '\u001f' || character === '\u007f')) {
    return message(texts => texts.runs.variant.long)
  }
  if (clean === original.trim()) return message(texts => texts.runs.variant.same)
  return ''
}

export async function saveVariant(study: Study, name: string) {
  const issue = variantNameIssue(name, study.name)
  if (issue) throw new Error(issue)
  const input: components['schemas']['InputVariantInput'] = { study, name: name.trim() }
  const result = await json<SavedStudy>('/api/v1/studio/studies/variant', undefined, JSON.stringify(input))
  if (!result || !sha256.test(result.id) || result.id !== result.resolved_study_sha256 || result.study?.name !== input.name) {
    throw new Error(message(texts => texts.runs.variant.notSaved))
  }
  return result
}

export async function prepareExport(record: Archive, kind: ExportKind) {
  const runId = record.manifest.run_id
  const input: components['schemas']['InputExportInput'] = { run_id: runId, kind }
  const reference = await json<ExportReference>('/api/v1/exports', undefined, JSON.stringify(input))
  const artifact = reference?.artifact
  if (!artifact || artifact.run_id !== runId || artifact.kind !== kind || artifact.state !== record.manifest.state
    || artifact.quality !== record.quality || !sha256.test(artifact.sha256)
    || reference.download_path !== `/api/v1/runs/${encodeURIComponent(runId)}/exports/${artifact.sha256}`) {
    throw new Error(message(texts => texts.runs.errors.exported))
  }
  return reference
}
