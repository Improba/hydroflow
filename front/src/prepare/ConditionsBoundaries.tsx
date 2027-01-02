import { useState } from 'react'
import { exact, message, t } from '../lang/index.ts'
import type { Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { ConditionActions, ConditionField, ConditionNumber, prefilled, useConditionsDraft } from './ConditionsFields.tsx'
import { ConditionsSignal } from './ConditionsSignals.tsx'
import { boundaryReason, boundarySignals, boundaryType, edges, hydraulicSegmentSpan, oppositeEdge, readBoundary, segmentedHydraulicTypes, showsInletSlope, signalDraft, tangentHelp, updateBoundary } from './conditions-model.ts'
import type { BoundaryDraft, BoundaryType, Edge, Segment, Signal } from './conditions-model.ts'

const hydraulicTypes: BoundaryType[] = ['wall', 'outflow', 'level', 'discharge', 'supercritical_inflow', 'periodic', 'river_inflow', 'river_level', 'normal_depth']
const dummyTypes: BoundaryType[] = ['wall', 'open']
const signalUnits = { stage: 'm', depth: 'm', inflow: 'm²/s', tangent: 'm/s', riverStage: 'm', river: 'm³/s' } as const

function boundarySummary(segments: Segment[]) {
  const { conditions: { boundaries: s }, common } = t()
  if (segments.length === 0) return s.missing
  if (segments.length > 1) return s.segments(segments.length)
  return common.boundaries[boundaryType(segments[0]!.condition)]
}

export function ConditionsBoundaries({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
  const { conditions: { boundaries: s }, common: { edges: edgeNames, boundaries: boundaryTypes } } = t()
  const [edge, setEdge] = useState<Edge>()
  const [position, setPosition] = useState(0)
  const { draft, error, edit, discard, apply } = useConditionsDraft<BoundaryDraft>(onPending)
  const { boundaries } = study.conditions
  const hydraulic = study.model === 'swe_2d'
  const segments = boundaries.filter(segment => segment.edge === edge)
  const segment = segments[position]
  const segmented = hydraulic && segments.length > 1
  const span = segmented && segment ? hydraulicSegmentSpan(study, segment) : undefined
  const editable = !segmented || segments.every(item => segmentedHydraulicTypes.includes(boundaryType(item.condition)))
  const types = segmented ? segmentedHydraulicTypes : hydraulic ? hydraulicTypes : dummyTypes
  const originalType = segment ? boundaryType(segment.condition) : undefined
  const currentType = draft?.type ?? originalType ?? ''
  const label = edge ? edgeNames[edge] : ''
  const id = `conditions-${edge}`
  const opposite = edge ? oppositeEdge[edge] : undefined
  const oppositeSegments = boundaries.filter(segment => segment.edge === opposite)
  const current = boundarySignals(segment?.condition)
  const modeReason = currentType && currentType === originalType ? boundaryReason(currentType, study) : undefined
  const offset = draft?.offset ?? exact(current.offset ?? 0)
  const offsetReason = draft?.offset === undefined
    ? current.offset === undefined ? s.offsetZero : s.offsetStudy
    : undefined
  const dryDepth = 'dry_depth' in study.numerics ? study.numerics.dry_depth : 0

  function showSignal(field: keyof typeof signalUnits, initial: Signal | undefined) {
    const meta = s.signals[field]
    const original = signalDraft(initial)
    return <ConditionsSignal id={`${id}-${field}`} label={s.signal(label, meta.label)} unit={signalUnits[field]}
      original={original} value={draft?.[field] ?? original}
      help={field === 'tangent' ? tangentHelp(study) : meta.help}
      edit={value => {
        if (currentType) edit({ ...draft, type: currentType, [field]: value })
      }} />
  }

  return <section className="editor-group conditions-boundaries">
    <h4>{s.title}</h4>
    <div className="conditions-edges" role="group" aria-label={s.edges}>
      {edges.map(item => <button key={item} type="button" className="conditions-edge"
        id={`conditions-edge-${item}`} aria-expanded={item === edge}
        aria-controls={item === edge ? 'conditions-edge-panel' : undefined}
        disabled={draft !== undefined && item !== edge} onClick={() => {
          if (draft) return
          setEdge(item === edge ? undefined : item)
          setPosition(0)
        }}>
        <strong>{edgeNames[item]}</strong>
        <span>{boundarySummary(boundaries.filter(existing => existing.edge === item))}</span>
      </button>)}
    </div>
    {edge && <div className="conditions-edge-panel" id="conditions-edge-panel" aria-label={s.controls(label)}>
      {!editable ? <p className="editor-error">
        {s.notHere}
      </p> : <>
        {segments.length > 1 && <ConditionField id={`${id}-segment`} label={s.segment(label)}>
          <select id={`${id}-segment`} value={position} disabled={draft !== undefined}
            aria-describedby={span ? `${id}-segment-span` : undefined}
            onChange={event => setPosition(Number(event.target.value))}>
            {segments.map((item, index) => <option value={index} key={item.start_index}>
              {segmented ? `${hydraulicSegmentSpan(study, item).cells} · ${boundaryTypes[boundaryType(item.condition)]}`
                : s.cells(item.start_index + 1, item.end_index_exclusive)}
            </option>)}
          </select>
        </ConditionField>}
        {span && <p className="editor-note" id={`${id}-segment-span`}>
          {span.indices} {s.span(span.axis, number(span.start_m), number(span.end_m), number(span.length_m))}
        </p>}
        <ConditionField id={`${id}-type`} label={s.condition(label, segmented)} rationale={modeReason}>
          <select id={`${id}-type`} value={currentType} {...prefilled(`${id}-type`, modeReason)}
            onChange={event => {
              const type = event.target.value as BoundaryType
              if (segmented && type === originalType) discard()
              else edit({ ...draft, type })
            }}>
            {!currentType && <option value="" disabled>{s.choose}</option>}
            {types.map(type => <option value={type} key={type}>
              {boundaryTypes[type]}
            </option>)}
          </select>
        </ConditionField>
        {currentType && !modeReason && <p className="editor-note">{boundaryReason(currentType, study)}</p>}
        {currentType === 'level' && showSignal('stage', current.stage)}
        {(currentType === 'discharge' || currentType === 'supercritical_inflow') && <>
          {currentType === 'supercritical_inflow' && showSignal('depth', current.depth)}
          {showSignal('inflow', current.inflow)}
        </>}
        {currentType === 'river_inflow' && <>
          {showSignal('river', current.river)}
          {showsInletSlope(study, current.inletSlope) && <>
            <ConditionNumber id={`${id}-inlet-slope`} label={s.riverSlope(label)}
              value={draft?.inletSlope ?? exact(current.inletSlope ?? '')}
              edit={value => edit({ ...draft, type: 'river_inflow', inletSlope: value })} />
            <p className="editor-note">{s.inletHelp}</p>
          </>}
        </>}
        {currentType === 'river_level' && showSignal('riverStage', current.riverStage)}
        {currentType === 'normal_depth' && <>
          <ConditionNumber id={`${id}-outlet-slope`} label={s.outletSlope(label)}
            value={draft?.outletSlope ?? exact(current.outletSlope ?? '')}
            edit={value => edit({ ...draft, type: 'normal_depth', outletSlope: value })} />
          <p className="editor-note">{s.outletHelp}</p>
        </>}
        {(currentType === 'level' || currentType === 'discharge' || currentType === 'supercritical_inflow') &&
          <details className="conditions-advanced">
            <summary>{s.tangent}</summary>
            <p className="editor-note">{edge === 'east' || edge === 'west' ? s.tangentNorth : s.tangentEast}</p>
            {showSignal('tangent', current.tangent ?? { constant: 0 })}
          </details>}
        {currentType === 'periodic' && opposite && <>
          <ConditionNumber id={`${id}-offset`} label={s.offset} rationale={offsetReason} value={offset}
            edit={value => edit({ ...draft, type: 'periodic', offset: value })} />
          <p className="editor-note">
            {oppositeSegments.length === 1 && boundaryType(oppositeSegments[0]!.condition) === 'periodic'
              ? s.paired(edgeNames[opposite])
              : s.willPair(edgeNames[opposite])}
          </p>
        </>}
        {draft && currentType !== 'periodic' && originalType === 'periodic' && opposite &&
          <p className="editor-note">{s.willWall(edgeNames[opposite])}</p>}
        {draft && <ConditionActions label={s.apply} focusId={`${id}-type`} error={error} discard={discard} apply={() => apply(() => {
          if (oppositeSegments.length > 1 && (draft.type === 'periodic' || originalType === 'periodic')) {
            throw new Error(message(texts => texts.conditions.errors.opposite))
          }
          change(updateBoundary(study, edge, segment, readBoundary(draft, segment?.condition, dryDepth)))
        })} />}
      </>}
    </div>}
  </section>
}
