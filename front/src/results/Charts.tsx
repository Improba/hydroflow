import { useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { MouseEvent } from 'react'
import uPlot from 'uplot'
import 'uplot/dist/uPlot.min.css'
import { bedName, Provenance } from '../prepare/TerrainFacts.tsx'
import { bedText } from '../prepare/terrain.ts'
import type { Study } from '../studio/api.ts'
import { frameOffset, profilePlot, profileSpanAt, sampleAtOrBefore, sampleMarks, seriesMark, seriesPlot } from './chart-data.ts'
import type { PlotColumn, PlotData, SampleMark } from './chart-data.ts'
import type { SampledProfile, SampledSeries, SamplingSource } from './types.ts'
import './charts.css'

const axisFont = '11px system-ui, sans-serif'
const axisNumber = new Intl.NumberFormat('en', { maximumSignificantDigits: 4, useGrouping: false })

function exact(value: number | null | undefined, unit: string) {
  return value == null ? 'Unavailable' : `${value} ${unit}`
}

function qualityNote({ quality, stored_frames, scheduled_frames }: SamplingSource) {
  const notices = []
  if (quality === 'unconverged') notices.push('Run did not converge')
  if (quality === 'failed') notices.push('Run failed')
  if (quality === 'partial' || (stored_frames > 0 && stored_frames < scheduled_frames)) {
    notices.push(`Partial archive · ${stored_frames} of ${scheduled_frames} scheduled frames saved`)
  }
  return notices.join(' · ')
}

function pointDiagnostic({ data, source }: SampledSeries) {
  if (data.kind !== 'point') return ''
  const { applicability } = data
  const notes = []
  if (applicability.status === 'excluded') {
    notes.push(applicability.position === 'edge' ? 'Excluded (mask edge)' : 'Excluded (inside mask)')
  }
  if (applicability.status === 'unverified') {
    const reason = {
      missing_mask: 'no exclusion mask', registration: 'uncertain mask registration', outside_domain: 'outside the grid',
    }[applicability.reason]
    notes.push(`Unverified (${reason})`)
  }
  if (source.quality === 'failed') notes.push('Run failed')
  else if (source.quality === 'unconverged') notes.push('Run did not converge')
  else if (source.quality !== 'complete' || source.state !== 'completed' || source.stored_frames < source.scheduled_frames) {
    notes.push('Incomplete archive')
  }
  return notes.length ? `Diagnostic · ${notes.join(' · ')}` : ''
}

function plotAxis(scale: string, side: uPlot.Axis.Side, label: string, stroke = '#526671'): uPlot.Axis {
  return {
    scale, side, label, labelFont: axisFont, labelSize: 16, stroke, font: axisFont,
    size: side === 2 ? 20 : 49, gap: 4, space: side === 2 ? 58 : 38,
    values: (_plot, ticks) => ticks.map(value => {
      const magnitude = Math.abs(value)
      return magnitude >= 1e5 || (magnitude > 0 && magnitude < 1e-3)
        ? value.toExponential(2) : axisNumber.format(value)
    }),
    ticks: { size: 4, stroke: '#cddcde' }, grid: { show: side !== 1, stroke: '#e5edef' },
    border: { show: true, stroke: '#cddcde' },
  }
}

function valueRange(scale: PlotColumn['scale']): uPlot.Range.Function {
  return (_plot, min, max) => {
    if (!Number.isFinite(min) || !Number.isFinite(max)) return scale === 'discharge' ? [-1, 1] : [0, 1]
    if (scale === 'elevation') {
      const pad = (max - min) * .1 || Math.max(.1, Math.abs(min) * .004)
      return [min - pad, max + pad]
    }
    if (scale === 'depth') return [0, max > 0 ? max * 1.08 : 1]
    const low = Math.min(0, min)
    const high = Math.max(0, max)
    const pad = (high - low) * .08 || .1
    return [low - pad, high + pad]
  }
}

function spanPaths(starts: number[], ends: number[], column: PlotColumn): uPlot.Series.PathBuilder {
  return (plot, _series, first, last) => {
    const stroke = new Path2D()
    for (let index = first; index <= last; index++) {
      const value = column.values[index]
      if (value == null) continue
      const y = plot.valToPos(value, column.scale, true)
      stroke.moveTo(plot.valToPos(starts[index]!, 'x', true), y)
      stroke.lineTo(plot.valToPos(ends[index]!, 'x', true), y)
    }
    return { stroke }
  }
}

function drawSampleMarks(plot: uPlot, marks: PlotData['marks']) {
  if (marks.length === 0) return
  const { ctx, bbox } = plot
  const height = 3 * uPlot.pxRatio
  const top = bbox.top! + bbox.height! - height
  const left = bbox.left!
  const right = left + bbox.width!
  const paths = { dry: new Path2D(), thin_film: new Path2D(), missing: new Path2D() }
  const ends = { dry: left, thin_film: left, missing: left }
  for (const mark of marks) {
    const first = Math.min(right - 1, Math.max(left, Math.floor(plot.valToPos(mark.start, 'x', true))))
    const end = Math.min(right, Math.max(first + 1, Math.ceil(plot.valToPos(mark.end, 'x', true))))
    const start = Math.max(first, ends[mark.kind])
    if (end <= start) continue
    paths[mark.kind].rect(start, top, end - start, height)
    ends[mark.kind] = end
  }
  ctx.save()
  for (const kind of Object.keys(paths) as SampleMark[]) {
    ctx.fillStyle = sampleMarks[kind].color
    ctx.fill(paths[kind])
  }
  ctx.restore()
}

function seriesPoints(values: PlotColumn['values']): uPlot.Series.Points {
  if (values.length <= 18) return { show: true, size: 5, width: 1.2 }
  const isolated: number[] = []
  for (let index = 0; index < values.length; index++) {
    if (values[index] !== null && values[index - 1] == null && values[index + 1] == null) isolated.push(index)
  }
  return { show: false, size: 5, width: 1.2, filter: isolated.length > 0 ? isolated : null }
}

function makeOptions(data: PlotData, width: number, height: number, positionCursors: (plot: uPlot) => void) {
  const scales: uPlot.Scales = { x: { time: false, range: data.domain } }
  const axes = [plotAxis('x', 2, data.xLabel)]
  const series: uPlot.Series[] = [{}]
  const spans = data.ends
  for (const column of data.columns) {
    if (!scales[column.scale]) {
      const side = column.scale === 'velocity' ? 1 : 3
      const label = {
        depth: 'Depth', discharge: 'Discharge', velocity: 'Velocity', elevation: 'Elevation', difference: 'B − A',
      }[column.scale]
      const color = column.scale === 'elevation' ? '#526671' : column.color
      axes.push(plotAxis(column.scale, side, `${label} (${column.unit})`, color))
      scales[column.scale] = { range: valueRange(column.scale) }
    }
    series.push({
      scale: column.scale, stroke: column.color, dash: column.dash, width: 1.65, spanGaps: false,
      paths: spans ? spanPaths(data.x, spans, column) : undefined,
      points: spans ? { show: false } : seriesPoints(column.values),
    })
  }
  const options: uPlot.Options = {
    width, height, scales, axes, series, padding: [9, 8, 0, 6],
    legend: { show: false }, cursor: { show: false },
    hooks: { drawAxes: [plot => drawSampleMarks(plot, data.marks)], draw: [positionCursors] },
  }
  return options
}

type PlotSelection = { start: number; end?: number }
type Cursors = { selected?: PlotSelection; preview?: PlotSelection }
type PlotPointer = { value: number; tolerance: number }

function placeCursor(plot: uPlot, element: HTMLElement, selection: PlotSelection | undefined) {
  const scale = plot.scales.x
  element.hidden = selection === undefined || scale?.min == null || scale.max == null
  if (element.hidden || !selection) return
  const start = plot.valToPos(selection.start, 'x')
  const end = selection.end === undefined ? start : plot.valToPos(selection.end, 'x')
  element.style.transform = `translateX(${start}px)`
  element.style.width = `${Math.max(1, end - start)}px`
}

function ChartPlot({ data, cursors, onPreview, onPick }: {
  data: PlotData
  cursors: Cursors
  onPreview?: (point: PlotPointer | null) => void
  onPick: (point: PlotPointer) => void
}) {
  const host = useRef<HTMLDivElement>(null)
  const plot = useRef<uPlot | null>(null)
  const currentCursors = useRef(cursors)
  const paint = useRef<(() => void) | null>(null)

  useLayoutEffect(() => {
    const container = host.current
    if (!container) return
    const selected = document.createElement('div')
    selected.className = 'plot-cursor plot-cursor-selected'
    selected.classList.toggle('plot-span', data.ends !== undefined)
    const preview = document.createElement('div')
    preview.className = 'plot-cursor plot-cursor-preview'
    function sync(instance: uPlot) {
      placeCursor(instance, selected, currentCursors.current.selected)
      placeCursor(instance, preview, currentCursors.current.preview)
    }
    const options = makeOptions(data, Math.max(160, container.clientWidth), container.clientHeight, sync)
    const instance = new uPlot(options, [data.x, ...data.columns.map(column => column.values)], container)
    instance.over.append(selected, preview)
    plot.current = instance
    paint.current = () => sync(instance)
    const observer = new ResizeObserver(() => {
      const width = container.clientWidth
      const height = container.clientHeight
      if (width > 0 && height > 0 && (width !== instance.width || height !== instance.height)) {
        instance.setSize({ width, height })
      }
    })
    observer.observe(container)
    return () => {
      observer.disconnect()
      paint.current = null
      plot.current = null
      instance.destroy()
    }
  }, [data])

  useLayoutEffect(() => {
    currentCursors.current = cursors
    paint.current?.()
  }, [cursors])

  function pointerValue(event: MouseEvent<HTMLDivElement>) {
    const instance = plot.current
    if (!instance || event.target !== instance.over) return null
    const position = event.clientX - instance.over.getBoundingClientRect().left
    const value = instance.posToVal(position, 'x')
    return { value, tolerance: instance.posToVal(position + .5, 'x') - value }
  }

  return <div ref={host} className="result-plot" aria-hidden="true"
    onPointerMove={onPreview ? event => onPreview(event.pointerType === 'touch' ? null : pointerValue(event)) : undefined}
    onPointerLeave={onPreview ? () => onPreview(null) : undefined} onClick={event => {
      const value = pointerValue(event)
      if (value !== null) onPick(value)
    }} />
}

function ChartLegend({ data, time }: { data: PlotData; time?: boolean }) {
  const marks = useMemo(() => [...new Set(data.marks.map(mark => mark.kind))], [data])
  return <ul className="chart-legend" aria-label="Plot legend">
    {data.columns.map(column => <li key={column.label}>
      <i aria-hidden="true" className={`chart-swatch ${legendStyle(column)}`}
        style={{ color: column.color }} />{column.label} ({column.unit})
    </li>)}
    {marks.map(kind => <li key={kind}>
      <i aria-hidden="true" className="chart-mark" style={{ backgroundColor: sampleMarks[kind].color }} />
      {sampleMarks[kind].label}
    </li>)}
    {time && <li><i aria-hidden="true" className="chart-saved-mark" />Saved time</li>}
  </ul>
}

function legendStyle(column: PlotColumn) {
  if (!column.dash) return 'solid'
  return column.dash[0] === 2 ? 'dotted' : 'dashed'
}

function Readings({ columns, offset }: { columns: PlotColumn[]; offset: number }) {
  return <dl className="chart-readings">
    {columns.map(column => <div key={column.label}>
      <dt>{column.label}</dt><dd>{exact(column.values[offset], column.unit)}</dd>
    </div>)}
  </dl>
}

function valueText(data: PlotData, offset: number) {
  return data.columns.map(column => `${column.label} ${exact(column.values[offset], column.unit)}`).join(', ')
}

export function SeriesChart({ series, index, choose }: { series: SampledSeries; index: number; choose: (index: number) => void }) {
  const data = useMemo(() => seriesPlot(series), [series])
  const { samples } = series.data
  const offset = frameOffset(samples, index)
  const saved = samples[offset]
  const selectedTime = saved?.elapsed_s ?? index * series.source.period_s
  const selectedMark = saved ? seriesMark(saved) : 'missing'
  const quality = qualityNote(series.source)
  const [hover, setHover] = useState<{ series: SampledSeries; offset: number } | null>(null)
  const previewOffset = hover?.series === series && hover.offset !== offset ? hover.offset : -1
  const preview = samples[previewOffset]
  const previewMark = preview && seriesMark(preview)
  const last = Math.max(0, series.source.stored_frames - 1)
  const diagnostic = pointDiagnostic(series)
  const selectedDiagnostic = data.columns.some(column => column.values[offset] != null) ? diagnostic : ''
  const previewDiagnostic = data.columns.some(column => column.values[previewOffset] != null) ? diagnostic : ''

  function onPreview(point: PlotPointer | null) {
    const hovered = point === null ? -1 : sampleAtOrBefore(samples, point.value, point.tolerance)
    setHover(previous => {
      if (hovered < 0) return null
      return previous?.series === series && previous.offset === hovered ? previous : { series, offset: hovered }
    })
  }

  const section = series.data.kind === 'section'
  return <figure className="result-chart series-chart" aria-label={section ? 'Section discharge series' : 'Point time series'}>
    {quality && <p className="chart-quality">{quality}</p>}
    {samples.length > 0 ? <>
      <ChartLegend data={data} time />
      <ChartPlot data={data} cursors={{ selected: { start: selectedTime }, preview: preview && { start: preview.elapsed_s } }}
        onPreview={onPreview} onPick={({ value, tolerance }) => {
          const sample = samples[sampleAtOrBefore(samples, value, tolerance)]
          if (sample) choose(sample.frame_index)
        }} />
      <p className="chart-note">Point to preview. Clicking selects the latest saved sample at or before that time.
        {section && ' Positive discharge is toward the left when facing from start to end.'}</p>
      <label className="chart-slider"><span>Saved time</span>
        <input type="range" min={0} max={Math.max(1, last)} value={index} disabled={last === 0}
          aria-label="Chart saved time" aria-valuetext={[`${selectedTime} seconds`, selectedDiagnostic,
            selectedMark && sampleMarks[selectedMark].label, valueText(data, offset)].filter(Boolean).join(', ')}
          onChange={event => { setHover(null); choose(event.currentTarget.valueAsNumber) }} />
      </label>
      <div className={selectedDiagnostic ? 'chart-selected chart-diagnostic' : 'chart-selected'} data-frame={index}>
        <p className="chart-reading-heading"><strong>Selected sample</strong>
          <time dateTime={`PT${selectedTime}S`}>{selectedTime} s</time>
          {selectedDiagnostic && <span className="chart-status diagnostic">{selectedDiagnostic}</span>}
          {selectedMark && <span className={`chart-status ${selectedMark}`}>{sampleMarks[selectedMark].label}</span>}</p>
        <Readings columns={data.columns} offset={offset} />
      </div>
      {preview && <div className={previewDiagnostic ? 'chart-preview chart-diagnostic' : 'chart-preview'}>
        <p className="chart-reading-heading"><strong>Preview</strong>
          <time dateTime={`PT${preview.elapsed_s}S`}>{preview.elapsed_s} s</time>
          {previewDiagnostic && <span className="chart-status diagnostic">{previewDiagnostic}</span>}
          {previewMark && <span className={`chart-status ${previewMark}`}>{sampleMarks[previewMark].label}</span>}</p>
        <Readings columns={data.columns} offset={previewOffset} />
      </div>}
    </> : <p className="chart-note">No saved samples are available for this series.</p>}
  </figure>
}

export function ProfileChart({ profile, terrain }: { profile: SampledProfile; terrain: Study['domain']['terrain_metadata'] }) {
  const data = useMemo(() => profilePlot(profile), [profile])
  const [selected, setSelected] = useState(0)
  const index = Math.min(selected, profile.spans.length - 1)
  const span = profile.spans[index]
  const quality = qualityNote(profile.source)
  const unit = profile.units.distance
  const distance = span ? `${span.start_distance_m} to ${span.end_distance_m} ${unit}` : 'Unavailable'
  const selection = span && { start: span.start_distance_m, end: span.end_distance_m }
  const status = span && span.wetness !== 'wet' ? sampleMarks[span.wetness].label : null

  return <figure className="result-chart profile-chart" aria-label="Bed and water surface profile">
    {quality && <p className="chart-quality">{quality}</p>}
    <div className="chart-provenance">
      {terrain ? <p><strong>{bedName(terrain.bed)}</strong> <span>{bedText(terrain.bed)}</span></p>
        : <p><strong>Bed provenance unknown</strong> <span>This run records no bed source or assumption.</span></p>}
      <p><strong>Calculated water surface</strong> <span>Bed elevation plus saved water depth.</span></p>
      {!!terrain?.provenance?.length && <details className="terrain-evidence">
        <summary>Terrain source details</summary>
        <Provenance entries={terrain.provenance} artefact={terrain.artefact_sha256} />
      </details>}
    </div>
    {span ? <>
      <ChartLegend data={data} />
      <ChartPlot data={data} cursors={{ selected: selection }} onPick={({ value }) => {
        const offset = profileSpanAt(profile.spans, value)
        if (offset >= 0) setSelected(offset)
      }} />
      <p className="chart-note">One horizontal segment per sampled cell. Distance increases from start to end.
        {profile.elapsed_s === null && ' No water surface is available without a saved frame.'}</p>
      <label className="chart-slider"><span>Profile span</span>
        <input type="range" min={0} max={Math.max(1, profile.spans.length - 1)} value={index}
          disabled={profile.spans.length < 2} aria-label="Profile span"
          aria-valuetext={`${distance}, ${status ? `${status}, ` : ''}${valueText(data, index)}`}
          onChange={event => setSelected(event.currentTarget.valueAsNumber)} />
      </label>
      <div className="chart-selected" data-span={index}>
        <p className="chart-reading-heading"><strong>Selected span</strong><span>{distance}</span>
          {status && <span className={`chart-status ${span.wetness}`}>{status}</span>}
          {profile.elapsed_s !== null && <time dateTime={`PT${profile.elapsed_s}S`}>{profile.elapsed_s} s</time>}</p>
        <Readings columns={data.columns} offset={index} />
      </div>
    </> : <p className="chart-note">No cell spans are available along this profile.</p>}
  </figure>
}

export function DifferenceChart({ data, index, choose }: { data: PlotData; index: number; choose: (index: number) => void }) {
  const time = data.x[index]
  return <figure className="result-chart series-chart" aria-label="Probe difference over saved time">
    <ChartLegend data={data} time />
    <ChartPlot data={data} cursors={{ selected: time === undefined ? undefined : { start: time } }}
      onPick={({ value }) => {
        let next = 0
        while (next + 1 < data.x.length && data.x[next + 1]! <= value) next++
        choose(next)
      }} />
    <div className="chart-selected" data-frame={index}>
      <p className="chart-reading-heading"><strong>Selected sample</strong><time dateTime={`PT${time}S`}>{time} s</time></p>
      <Readings columns={data.columns} offset={index} />
    </div>
  </figure>
}
