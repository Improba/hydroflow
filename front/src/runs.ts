import type { paths } from './generated/openapi.ts'
import { message, t } from './lang/index.ts'
import { runListPath } from './run-list-path.ts'

type ListOperation = paths[typeof runListPath]['post']
type ListInput = ListOperation['requestBody']['content']['application/json']
type RunList = ListOperation['responses'][200]['content']['application/json']
type RunSummary = RunList['runs'][number]

function isRunSummary(value: unknown): value is RunSummary {
  if (typeof value !== 'object' || value === null) return false
  const run = value as Record<string, unknown>
  return typeof run.run_id === 'string'
    && typeof run.model === 'string'
    && Object.hasOwn(t().common.models, run.model)
    && typeof run.state === 'string'
    && Object.hasOwn(t().common.states, run.state)
    && typeof run.queued_at === 'string'
    && Number.isFinite(Date.parse(run.queued_at))
    && typeof run.resolved_study_sha256 === 'string'
}

function isRunList(value: unknown): value is RunList {
  if (typeof value !== 'object' || value === null) return false
  const list = value as Record<string, unknown>
  return typeof list.label === 'string' && Array.isArray(list.runs) && list.runs.every(isRunSummary)
    && Array.isArray(list.damaged_run_ids ?? [])
}

export async function listRuns(request = fetch): Promise<{ runs: RunSummary[]; damaged: string[] }> {
  const input: ListInput = {}
  let response: Response
  try {
    response = await request(runListPath, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input),
      credentials: 'omit',
    })
  } catch {
    throw new Error(message(texts => texts.common.errors.offlineRuns))
  }
  if (!response.ok) {
    throw new Error(message(texts => texts.common.errors.statusRuns(response.status)))
  }
  const payload: unknown = await response.json().catch(() => undefined)
  if (!isRunList(payload)) {
    throw new Error(message(texts => texts.common.errors.runList))
  }
  return { runs: payload.runs, damaged: payload.damaged_run_ids ?? [] }
}
