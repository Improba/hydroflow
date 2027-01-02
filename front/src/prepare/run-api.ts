import type { components } from '../generated/openapi.ts'
import { message, t } from '../lang/index.ts'
import { json, request } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'

export type RunEstimate = components['schemas']['OutputStudyEstimate']
export type LaunchedRun = components['schemas']['OutputLaunchedRun']
export type RunProgress = components['schemas']['OutputRunProgress']

type ValidatedStudy = components['schemas']['OutputValidatedStudy']
type Cancellation = components['schemas']['OutputCancellation']

export type CheckedRun = {
  source: string
  digest: string
  estimate: RunEstimate
}

const studyApi = '/api/v1/studio'

function runPath(id: string) {
  return `/api/v1/runs/${encodeURIComponent(id)}`
}

export async function checkRun(source: string, signal: AbortSignal, onValidated: (digest: string) => void): Promise<CheckedRun> {
  const validated = await json<ValidatedStudy>(`${studyApi}/validate`, signal, source)
  const digest = validated.resolved_study_sha256
  onValidated(digest)
  const estimate = await json<RunEstimate>(`${studyApi}/estimate`, signal, source)
  if (estimate.resolved_study_sha256 !== digest) {
    throw new Error(message(texts => texts.runs.errors.estimate))
  }
  return { source, digest, estimate }
}

export async function launchRun(checked: CheckedRun): Promise<LaunchedRun> {
  const response = await request(`${studyApi}/launch`, undefined, checked.source, {
    'X-HydroFlow-Study-SHA256': checked.digest,
  })
  return response.json() as Promise<LaunchedRun>
}

export async function monitorRun(id: string, signal: AbortSignal) {
  const run = await json<RunProgress>(`${runPath(id)}/monitor`, signal)
  if (run.run_id !== id) throw new Error(message(texts => texts.runs.errors.progress))
  return run
}

export async function cancelRun(id: string) {
  const response = await json<Cancellation>(`${runPath(id)}/cancel`, undefined, '')
  if (response.run_id !== id || !response.cancellation_requested) {
    throw new Error(message(texts => texts.runs.errors.cancel))
  }
}

export function isActiveRun(state: RunProgress['state']) {
  return state === 'queued' || state === 'running'
}

export function progressMetric(model: Study['model'], run: RunProgress) {
  const hydraulic = model === 'swe_2d'
  const value = hydraulic ? run.elapsed_s : run.step
  return value === undefined ? undefined : {
    label: hydraulic ? t().runs.simulated : t().runs.steps,
    value,
    total: run.total_steps,
    unit: hydraulic ? ' s' : '',
  }
}
