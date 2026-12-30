import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import type { MapCell } from '../map/grid.ts'
import { pointSeries } from '../results/observations.ts'
import { ApplicabilityNote } from '../results/Readings.tsx'
import type { PlotData } from '../results/chart-data.ts'
import type { Peak, PointSample, PointTarget } from '../results/types.ts'
import { qualityLabels } from '../prepare/run-api.ts'
import { errorMessage } from '../studio/api.ts'
import { bridgeProbe, isBridgeExercise } from '../studio/example-studies.ts'
import { number } from '../studio/grid.ts'
import { useResource } from '../studio/useResource.ts'
import { commonOutputs, difference, dryThreshold, peakDifference, sameValue } from './model.ts'
import type { ArchivePair, Pair } from './model.ts'

const DifferenceChart = lazy(() => import('../results/Charts.tsx').then(module => ({ default: module.DifferenceChart })))

type PointResult = Awaited<ReturnType<typeof pointSeries>>
type ProbeResult = PromiseSettledResult<PointResult> | null
type Time = { count: number; period: number }

async function readPoint(runId: string, target: PointTarget | null, signal: AbortSignal): Promise<ProbeResult> {
  if (!target) return null
  try {
    return { status: 'fulfilled', value: await pointSeries(runId, target, signal) }
  } catch (reason) {
    return { status: 'rejected', reason: errorMessage(reason) }
  }
}

function peakText(peak: Peak, unit: string, bridgeDepth = false) {
  return peak ? `${bridgeDepth ? peak.value.toFixed(2) : peak.value} ${unit} at ${peak.elapsed_s} s` : 'Unavailable'
}

function ProbeReading({ side, result, bridgeDepth }: { side: string; result: ProbeResult; bridgeDepth: boolean }) {
  if (result === null) return <p><strong>{side}</strong> · No probe with this name.</p>
  if (result.status === 'rejected') return <p role="alert"><strong>{side}</strong> · {String(result.reason)}</p>
  const { data, source } = result.value
  const depth = data.peaks.depth
  return <div className="comparison-probe-reading" data-side={side.toLowerCase()}>
    <strong>{side} · {qualityLabels[source.quality]}</strong>
    <ApplicabilityNote decision={data.applicability} />
    <dl><div><dt>Recorded peak depth</dt><dd data-testid="comparison-recorded-peak-depth"
      data-value={depth?.value} data-elapsed={depth?.elapsed_s}>{peakText(depth, data.units.depth, bridgeDepth)}</dd></div>
      <div><dt>Recorded peak speed</dt><dd data-testid="comparison-recorded-peak-speed">{peakText(data.peaks.speed, data.units.velocity)}</dd></div></dl>
  </div>
}

function PeakDelta({ quantity, left, right, unit, studyNames }: {
  quantity: 'depth' | 'speed'; left: Peak; right: Peak; unit: string; studyNames?: Pair<string>
}) {
  const result = peakDifference(left, right)
  const label = `Saved peak ${quantity} difference`
  const sign = result && result.value > 0 ? '+' : ''
  return <div className="comparison-peak-delta">
    <h4>{label}</h4>
    {result ? <p>
      <output data-testid={`comparison-peak-${quantity}-difference`} data-value={result.value}
        aria-label={`${label}, B minus A: ${sign}${result.value} ${unit}`}>
        {sign}{number(result.value)} {unit}
      </output>
      <span>{result.direction}</span>
    </p> : <p>Withheld · Both saved peaks are required.</p>}
    {studyNames && result && result.value !== 0 && <p data-testid="bridge-deeper-study">
      <strong>{studyNames[result.value > 0 ? 1 : 0]}</strong> recorded the greater peak depth at the bridge.
    </p>}
  </div>
}

function sampleAt(run: PointResult, elapsed: number) {
  return run.data.samples[elapsed / run.source.period_s]
}

function probePlot([a, b]: Pair<PointResult>, time: Time, quantity: 'depth' | 'speed'): PlotData {
  const x = Array.from({ length: time.count }, (_, i) => i * time.period)
  const value = (sample?: PointSample) => quantity === 'depth' ? sample?.depth_m : sample?.speed_m_s
  return {
    x, xLabel: 'Elapsed time (s)', domain: [0, Math.max(time.period, x.at(-1) ?? time.period)], marks: [],
    columns: [{
      label: quantity === 'depth' ? 'Water depth difference' : 'Speed difference',
      unit: quantity === 'depth' ? a.data.units.depth : a.data.units.velocity,
      scale: 'difference', color: '#087564',
      values: x.map(elapsed => {
        const left = sampleAt(a, elapsed)
        const right = sampleAt(b, elapsed)
        if (left?.elapsed_s !== elapsed || right?.elapsed_s !== elapsed) return null
        if (quantity === 'speed' && (left.wetness !== 'wet' || right.wetness !== 'wet')) return null
        return difference(value(left), value(right))
      }),
    }],
  }
}

function ProbeResults({ records, runs, blocked, ready, time, index, choose, bridgeDepth }: {
  records: Pair<ProbeResult>; runs: ArchivePair; blocked: string; ready: boolean
  time: Time; index: number; choose: (index: number) => void; bridgeDepth: boolean
}) {
  const a = records[0]?.status === 'fulfilled' ? records[0].value : null
  const b = records[1]?.status === 'fulfilled' ? records[1].value : null
  const quantities = commonOutputs(runs)
  const has = (name: string) => quantities.some(output => output.name === name)
  const depth = has('depth') && a?.data.units.depth === b?.data.units.depth
  const speed = depth && has('velocity_east') && has('velocity_north')
    && a?.data.units.velocity === b?.data.units.velocity
    && dryThreshold(runs[0].study) === dryThreshold(runs[1].study)
  const sameSchedule = !!a && !!b &&
    a.source.start_time_utc === b.source.start_time_utc && a.source.period_s === b.source.period_s &&
    a.source.stored_frames === b.source.stored_frames && a.source.scheduled_frames === b.source.scheduled_frames
  const [quantity, setQuantity] = useState<'depth' | 'speed'>(depth ? 'depth' : 'speed')
  const reason = blocked || (!a || !b ? 'Both runs must contain a reading at this probe.' :
    a.source.quality !== 'complete' || b.source.quality !== 'complete' ? 'Both probe series must come from complete results.' :
    !sameValue(a.data.point, b.data.point) ? 'The recorded probe coordinates differ.' :
    a.data.applicability.status !== 'outside_mask' || b.data.applicability.status !== 'outside_mask'
      ? 'Both locations must be verified outside their exclusion masks.'
      : !depth && !speed ? 'The runs share no supported saved probe quantities.'
        : '')
  const data = useMemo(() => ready && !reason && a && b ? probePlot([a, b], time, quantity) : null,
    [ready, reason, a, b, time, quantity])
  return <>
    <div className="comparison-probe-grid">
      <ProbeReading side="A" result={records[0]} bridgeDepth={bridgeDepth} />
      <ProbeReading side="B" result={records[1]} bridgeDepth={bridgeDepth} />
    </div>
    <div className="comparison-probe-difference" data-testid="comparison-probe-difference">
      <h3>Probe difference · B − A</h3>
      {reason ? <p className="comparison-warning" role="status"><strong>Comparison withheld.</strong> {reason}</p>
        : !ready ? <p role="status">Checking comparison compatibility…</p>
          : data && a && b && <>
            <section className="comparison-peak-differences" aria-label="Differences between saved peaks">
              <p>Each run’s peak is taken over its saved samples.</p>
              {sameSchedule ? <div>
                {depth && <PeakDelta quantity="depth" left={a.data.peaks.depth} right={b.data.peaks.depth} unit={a.data.units.depth}
                  studyNames={bridgeDepth ? [runs[0].study.name, runs[1].study.name] : undefined} />}
                {speed && <PeakDelta quantity="speed" left={a.data.peaks.speed} right={b.data.peaks.speed} unit={a.data.units.velocity} />}
              </div> : <p className="comparison-warning">Peak differences withheld. The probe sampling schedules differ.</p>}
            </section>
            <h4 className="comparison-series-title">Difference at each saved time</h4>
            <label className="comparison-field">Probe quantity
              <select aria-label="Probe quantity" value={quantity}
                onChange={event => setQuantity(event.currentTarget.value === 'speed' ? 'speed' : 'depth')}>
                {depth && <option value="depth">Water depth</option>}
                {speed && <option value="speed">Speed</option>}
              </select>
            </label>
            {data.columns[0]?.values.some(value => value !== null) ? <Suspense fallback={<p role="status">Opening plot…</p>}>
              <DifferenceChart data={data} index={index} choose={choose} />
            </Suspense> : <p>No paired samples are available for this quantity.</p>}
            {quantity === 'speed' && <p className="muted">Speed differences are available at times when both cells were wet.</p>}
          </>}
    </div>
  </>
}

export function Probes({ runs, blocked, ready, time, index, choose, cell }: {
  runs: ArchivePair; blocked: string; ready: boolean; time: Time; index: number; choose: (index: number) => void
  cell: MapCell | null
}) {
  const [a, b] = runs
  const namesA = a.study.domain.probes
  const namesB = b.study.domain.probes
  const names = useMemo(() => [...new Set([...(namesA ?? []), ...(namesB ?? [])].map(probe => probe.id))], [namesA, namesB])
  const [id, setId] = useState(names[0] ?? '')
  const bridgeDepth = id === bridgeProbe && isBridgeExercise(a.study) && isBridgeExercise(b.study)
  const point = id ? null : cell
  const load = useCallback((signal: AbortSignal) => {
    const atCell: PointTarget | null = point ? { target: 'point', point: { easting_m: point.x, northing_m: point.y } } : null
    const target = (probes: typeof namesA): PointTarget | null =>
      probes?.some(probe => probe.id === id) ? { target: 'probe', id } : atCell
    return Promise.all([
      readPoint(a.manifest.run_id, target(namesA), signal),
      readPoint(b.manifest.run_id, target(namesB), signal),
    ])
  }, [a, b, id, namesA, namesB, point])
  const { resource, refresh } = useResource(load)
  return <section className="surface" aria-labelledby="comparison-probes-title" data-testid="comparison-probe">
    <div className="panel-heading"><h2 id="comparison-probes-title">Probe readings</h2>
      {names.length > 0 && <label className="comparison-field">Probe
        <select aria-label="Probe" value={id} onChange={event => setId(event.currentTarget.value)}>
          {names.map(name => <option value={name} key={name}>{name}</option>)}
          <option value="">Selected map cell</option>
        </select>
      </label>}
    </div>
    {!id && !point ? <p className="comparison-note">Select a cell on the map to plot its readings.</p>
      : <div className="comparison-probe-body">
        {resource.kind === 'loading' && <p role="status">Reading both probe archives…</p>}
        {resource.kind === 'ready' && <>
          <ProbeResults records={resource.value} runs={runs} blocked={blocked} ready={ready} time={time} index={index} choose={choose}
            bridgeDepth={bridgeDepth} />
          {resource.value.some(entry => entry?.status === 'rejected') &&
            <button type="button" className="button" onClick={refresh}>Retry probe readings</button>}
        </>}
        {resource.kind === 'error' && <p role="alert">{resource.message}</p>}
      </div>}
  </section>
}
