import { useEffect, useRef, useState } from 'react'
import { Icon } from '../studio/Icon.tsx'
import { BridgeInput, ReyranAssumptions } from '../studio/ExampleInputs.tsx'
import { ApiError, errorMessage } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { reyranBed } from '../studio/example-studies.ts'
import { RunMonitor, useRunMonitor } from './RunMonitor.tsx'
import { checkRun, isActiveRun, launchRun } from './run-api.ts'
import type { CheckedRun, LaunchedRun, RunEstimate } from './run-api.ts'

type Check = { study: Study } & (
  | { kind: 'validating' }
  | { kind: 'estimating'; digest: string }
  | { kind: 'ready'; checked: CheckedRun }
  | { kind: 'error'; digest?: string; message: string }
)
type EditorProps = { study: Study; change: (next: Study) => void; locked: boolean; setLocked: (locked: boolean) => void }
type SubmittedRun = LaunchedRun & { model: Study['model'] }

const count = new Intl.NumberFormat('en-GB')
const measure = new Intl.NumberFormat('en-GB', { maximumSignificantDigits: 4 })

function interval(low: string, high: string) {
  return low === high ? low : `${low}–${high}`
}

function bytes(value: number) {
  if (value >= 1e9) return `${measure.format(value / 1e9)} GB`
  if (value >= 1e6) return `${measure.format(value / 1e6)} MB`
  if (value >= 1e3) return `${measure.format(value / 1e3)} kB`
  return `${count.format(value)} B`
}

function runtime({ low, high }: RunEstimate['runtime_s']) {
  const scale = high >= 3600 ? { seconds: 3600, unit: 'h' } :
    high >= 60 ? { seconds: 60, unit: 'min' } : { seconds: 1, unit: 's' }
  return `${interval(measure.format(low / scale.seconds), measure.format(high / scale.seconds))} ${scale.unit}`
}

function Estimate({ estimate }: { estimate: RunEstimate }) {
  const items = [
    ['Cells', count.format(estimate.cells)],
    ['Time steps', interval(count.format(estimate.steps.low), count.format(estimate.steps.high))],
    ['Wall-clock runtime', runtime(estimate.runtime_s)],
    ['Peak worker memory', interval(bytes(estimate.peak_memory_bytes.low), bytes(estimate.peak_memory_bytes.high))],
    ['Field storage', interval(bytes(estimate.output_bytes.low), bytes(estimate.output_bytes.high))],
    ['Stored frames', count.format(estimate.frames)],
    ['Local threads', count.format(estimate.requested_threads)],
    ['Integration deadline', estimate.runtime_limit_ms === null ? 'None configured' : `${count.format(estimate.runtime_limit_ms / 1000)} s`],
  ]
  return <section className="run-estimate" aria-label="Run estimate" data-testid="run-estimate">
    <h3>Run estimate</h3>
    <dl>{items.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>
    <p className="editor-note">Actual runtime, peak worker memory and field storage can exceed these estimates.
      The integration deadline covers solver time.</p>
    {estimate.reference_exceeds_step_budget &&
      <p className="run-warning" role="status"><Icon name="limits" /><span>The reference scenario exceeds the solver’s step budget.
        Review the simulated duration and time-step settings.</span></p>}
    <details className="run-assumptions">
      <summary>Estimate assumptions</summary>
      <ul>{estimate.assumptions.map(assumption => <li key={assumption}>{assumption}</li>)}</ul>
    </details>
  </section>
}

function ModelScope({ study }: { study: Study }) {
  const bed = study.domain.terrain_metadata?.bed
  return <section className="editor-group run-scope" aria-label="Model and bed assumptions">
    <h3>Model and bed assumptions</h3>
    {study.model === 'swe_2d' ? <>
      <p className="editor-note">Depth-averaged 2D shallow water over a fixed bed. For research studies only.
        The model has limited evidence for transient flow and cannot predict flooding.</p>
      {!reyranBed(study) && <p className="editor-note">{bed?.kind === 'assumption' ? <><strong>Assumed bed.</strong> {bed.description}</> :
        bed?.kind === 'bathymetry' ? <><strong>Declared bathymetry.</strong> {bed.source}</> :
          'No bed declaration is stored. Verify that the terrain represents the bed before interpreting a run.'}</p>}
    </> : <p className="editor-note">Synthetic software test. Its fields carry no hydraulic meaning.</p>}
  </section>
}

function Checks({ check }: { check: Check | undefined }) {
  const digest = check?.kind === 'ready' ? check.checked.digest : check && 'digest' in check ? check.digest : undefined
  return <>
    {check?.kind === 'validating' && <p className="editor-note" role="status">Validating study inputs…</p>}
    {digest && <div className="run-validation">
      <p className="run-validation-status" role="status"><Icon name="check" /> Input checks passed</p>
      <p className="run-identifier"><span>Checked input SHA-256</span> <code>{digest}</code></p>
    </div>}
    {check?.kind === 'estimating' && <p className="editor-note" role="status">Estimating the validated study…</p>}
    {check?.kind === 'error' && <div className="run-summary" role="alert">
      <strong>{digest ? 'Estimate unavailable' : 'Validation could not complete'}</strong>
      <p className="editor-error">{check.message}</p>
    </div>}
    {check?.kind === 'ready' && <Estimate estimate={check.checked.estimate} />}
  </>
}

function checkError(error: unknown) {
  const message = errorMessage(error)
  if (error instanceof ApiError && error.status === 400) {
    return `${message} Review the indicated field in Prepare, then validate again.`
  }
  if (error instanceof ApiError && error.status === 413) {
    return `${message} Reduce the terrain grid size before checking this study again.`
  }
  return message
}

export function RunEditor({ study, locked, setLocked }: EditorProps) {
  const [check, setCheck] = useState<Check>()
  const [run, setRun] = useState<SubmittedRun>()
  const [starting, setStarting] = useState(false)
  const [launchError, setLaunchError] = useState('')
  const checkRequest = useRef<AbortController>(undefined)
  const launchPending = useRef(false)
  const current = check?.study === study ? check : undefined
  const checking = current?.kind === 'validating' || current?.kind === 'estimating'
  const monitor = useRunMonitor(run?.run_id)
  const runState = monitor.snapshot?.progress?.state
  const active = run !== undefined && (!runState || isActiveRun(runState))

  useEffect(() => () => checkRequest.current?.abort(), [])

  async function validate() {
    checkRequest.current?.abort()
    const controller = new AbortController()
    checkRequest.current = controller
    setCheck({ study, kind: 'validating' })
    setLaunchError('')
    let digest: string | undefined
    try {
      const checked = await checkRun(JSON.stringify(study), controller.signal, hash => {
        digest = hash
        if (!controller.signal.aborted) setCheck({ study, kind: 'estimating', digest: hash })
      })
      if (!controller.signal.aborted) setCheck({ study, kind: 'ready', checked })
    } catch (error) {
      if (!controller.signal.aborted) setCheck({ study, kind: 'error', digest, message: checkError(error) })
    }
  }

  async function start() {
    if (current?.kind !== 'ready' || locked || active || launchPending.current) return
    launchPending.current = true
    setStarting(true)
    setLocked(true)
    setLaunchError('')
    try {
      const submitted = await launchRun(current.checked)
      setRun({ ...submitted, model: study.model })
      if (submitted.resolved_study_sha256 !== current.checked.digest) {
        setLaunchError('The launch reported a different study SHA-256. Cancel the run and review the local server.')
        setCheck(undefined)
      }
    } catch (error) {
      const message = errorMessage(error)
      if (error instanceof ApiError && error.status === 409) {
        setCheck(undefined)
        setLaunchError(`The checked study could not be launched. ${message} Validate the study again.`)
      } else {
        setLaunchError(`Could not confirm the launch. ${message} Check the run history before retrying.`)
      }
    } finally {
      launchPending.current = false
      setStarting(false)
      setLocked(false)
    }
  }

  return <div className="run-editor">
    <BridgeInput study={study} />
    <ReyranAssumptions study={study} />
    <ModelScope study={study} />
    {run && <RunMonitor key={run.run_id} runId={run.run_id} model={run.model} monitor={monitor} />}
    <section className="editor-group run-checks" aria-label="Pre-run checks">
      {!current && <p className="editor-note">{check
        ? 'Study inputs changed. Validate and estimate this draft before starting.'
        : 'Check the prepared inputs and estimate the resources needed for a local run.'}</p>}
      <Checks check={current} />
      <div className="run-actions">
        <button type="button" className={current?.kind === 'ready' ? 'button' : 'button primary'}
          data-testid="run-validate" disabled={locked || starting || checking} onClick={() => { void validate() }}>
          <Icon name="check" /> Validate and estimate
        </button>
        <button type="button" className={current?.kind === 'ready' ? 'button primary' : 'button'}
          data-testid="run-start" disabled={locked || starting || active || current?.kind !== 'ready'} onClick={() => { void start() }}>
          {starting ? 'Starting local run…' : 'Start local run'}
        </button>
      </div>
      {launchError && <p className="editor-error" role="alert">{launchError}</p>}
    </section>
    <a className="run-history-link" href="#/runs" data-testid="run-history"><Icon name="archive" /> Run history <Icon name="chevron" /></a>
  </div>
}
