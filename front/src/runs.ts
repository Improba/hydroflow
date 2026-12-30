import type { paths } from './generated/openapi.ts'
import { runListPath } from './run-list-path.ts'

type ListOperation = paths[typeof runListPath]['post']
type ListInput = ListOperation['requestBody']['content']['application/json']
type RunList = ListOperation['responses'][200]['content']['application/json']
type RunSummary = RunList['runs'][number]

export const modelLabels = {
  dummy: 'Synthetic test',
  swe_2d: '2D hydraulics (research)',
} satisfies Record<RunSummary['model'], string>

export const stateLabels = {
  queued: 'Queued',
  running: 'Running',
  completed: 'Completed',
  failed: 'Failed',
  cancelled: 'Cancelled',
  interrupted: 'Interrupted',
} satisfies Record<RunSummary['state'], string>

function isRunSummary(value: unknown): value is RunSummary {
  if (typeof value !== 'object' || value === null) return false
  const run = value as Record<string, unknown>
  return typeof run.run_id === 'string'
    && typeof run.model === 'string'
    && Object.hasOwn(modelLabels, run.model)
    && typeof run.state === 'string'
    && Object.hasOwn(stateLabels, run.state)
    && typeof run.queued_at === 'string'
    && Number.isFinite(Date.parse(run.queued_at))
    && typeof run.resolved_study_sha256 === 'string'
}

function isRunList(value: unknown): value is RunList {
  if (typeof value !== 'object' || value === null) return false
  const list = value as Record<string, unknown>
  return typeof list.label === 'string' && Array.isArray(list.runs) && list.runs.every(isRunSummary)
}

export async function listRuns(request = fetch): Promise<RunSummary[]> {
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
    throw new Error('Check that the local HydroFlow server is running, then retry.')
  }
  if (!response.ok) {
    throw new Error(`The local API returned HTTP ${response.status}. Check the server, then retry.`)
  }
  const payload: unknown = await response.json().catch(() => undefined)
  if (!isRunList(payload)) {
    throw new Error('The local API returned an invalid run list.')
  }
  return payload.runs
}
