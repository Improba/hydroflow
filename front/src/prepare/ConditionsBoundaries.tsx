import { useState } from 'react'
import type { Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { ConditionActions, ConditionField, ConditionNumber, prefilled, useConditionsDraft } from './ConditionsFields.tsx'
import { ConditionsSignal } from './ConditionsSignals.tsx'
import { boundaryReason, boundarySignals, boundaryType, boundaryTypes, edgeNames, edges, hydraulicSegmentSpan, oppositeEdge, readBoundary, segmentedHydraulicTypes, showsInletSlope, signalDraft, slopeHelp, tangentHelp, updateBoundary } from './conditions-model.ts'
import type { BoundaryDraft, BoundaryType, Edge, Segment, Signal } from './conditions-model.ts'

const hydraulicTypes: BoundaryType[] = ['wall', 'outflow', 'level', 'discharge', 'supercritical_inflow', 'periodic', 'river_inflow', 'river_level', 'normal_depth']
const dummyTypes: BoundaryType[] = ['wall', 'open']
const signalFields = {
  stage: { label: 'Water level', unit: 'm', help: 'The elevation uses the same vertical datum as the bed.' },
  depth: { label: 'Inlet depth', unit: 'm', help: 'Inlet depth must exceed the solver’s dry-depth threshold.' },
  inflow: { label: 'Inflow', unit: 'm²/s', help: 'Positive values represent discharge into the study per metre of boundary.' },
  tangent: { label: 'Tangential velocity', unit: 'm/s', help: '' },
  riverStage: { label: 'River level', unit: 'm', help: 'The elevation uses the same vertical datum as the bed.' },
  river: { label: 'River discharge', unit: 'm³/s', help: 'Total discharge of the river, shared along this boundary. Zero lets no water in.' },
} as const

function boundarySummary(segments: Segment[]) {
  if (segments.length === 0) return 'Missing'
  if (segments.length > 1) return `${segments.length} segments`
  return boundaryTypes[boundaryType(segments[0]!.condition)]
}

export function ConditionsBoundaries({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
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
  const offset = draft?.offset ?? String(current.offset ?? 0)
  const offsetReason = draft?.offset === undefined
    ? current.offset === undefined ? 'Zero joins the two edges without shifting bed elevation.' : 'The study supplies this shift of the opposite bed.'
    : undefined
  const dryDepth = 'dry_depth' in study.numerics ? study.numerics.dry_depth : 0

  function showSignal(field: keyof typeof signalFields, initial: Signal | undefined) {
    const meta = signalFields[field]
    const original = signalDraft(initial)
    return <ConditionsSignal id={`${id}-${field}`} label={`${label} ${meta.label.toLowerCase()}`} unit={meta.unit}
      original={original} value={draft?.[field] ?? original}
      help={field === 'tangent' ? tangentHelp(study) : meta.help}
      edit={value => {
        if (currentType) edit({ ...draft, type: currentType, [field]: value })
      }} />
  }

  return <section className="editor-group conditions-boundaries">
    <h4>Boundary conditions</h4>
    <div className="conditions-edges" role="group" aria-label="Grid edges">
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
    {edge && <div className="conditions-edge-panel" id="conditions-edge-panel" aria-label={`${label} boundary controls`}>
      {!editable ? <p className="editor-error">
        This editor does not change segmented edges with a supercritical inflow or a periodic condition. Use the full study editor for this edge.
      </p> : <>
        {segments.length > 1 && <ConditionField id={`${id}-segment`} label={`${label} segment`}>
          <select id={`${id}-segment`} value={position} disabled={draft !== undefined}
            aria-describedby={span ? `${id}-segment-span` : undefined}
            onChange={event => setPosition(Number(event.target.value))}>
            {segments.map((item, index) => <option value={index} key={item.start_index}>
              {segmented ? `${hydraulicSegmentSpan(study, item).cells} · ${boundaryTypes[boundaryType(item.condition)]}`
                : `Cells ${item.start_index + 1} to ${item.end_index_exclusive}`}
            </option>)}
          </select>
        </ConditionField>}
        {span && <p className="editor-note" id={`${id}-segment-span`}>
          {span.indices} {span.axis} {number(span.start_m)} to {number(span.end_m)} m · {number(span.length_m)} m along the edge.
        </p>}
        <ConditionField id={`${id}-type`} label={`${label} ${segmented ? 'segment condition' : 'boundary'}`} rationale={modeReason}>
          <select id={`${id}-type`} value={currentType} {...prefilled(`${id}-type`, modeReason)}
            onChange={event => {
              const type = event.target.value as BoundaryType
              if (segmented && type === originalType) discard()
              else edit({ ...draft, type })
            }}>
            {!currentType && <option value="" disabled>Choose a boundary condition</option>}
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
            <ConditionNumber id={`${id}-inlet-slope`} label={`${label} river slope (m/m, optional)`}
              value={draft?.inletSlope ?? String(current.inletSlope ?? '')}
              edit={value => edit({ ...draft, type: 'river_inflow', inletSlope: value })} />
            <p className="editor-note">{slopeHelp.inlet}</p>
          </>}
        </>}
        {currentType === 'river_level' && showSignal('riverStage', current.riverStage)}
        {currentType === 'normal_depth' && <>
          <ConditionNumber id={`${id}-outlet-slope`} label={`${label} outlet slope (m/m)`}
            value={draft?.outletSlope ?? String(current.outletSlope ?? '')}
            edit={value => edit({ ...draft, type: 'normal_depth', outletSlope: value })} />
          <p className="editor-note">{slopeHelp.outlet}</p>
        </>}
        {(currentType === 'level' || currentType === 'discharge' || currentType === 'supercritical_inflow') &&
          <details className="conditions-advanced">
            <summary>Tangential velocity</summary>
            <p className="editor-note">Positive velocity points {edge === 'east' || edge === 'west' ? 'north' : 'east'} along the boundary.</p>
            {showSignal('tangent', current.tangent ?? { constant: 0 })}
          </details>}
        {currentType === 'periodic' && opposite && <>
          <ConditionNumber id={`${id}-offset`} label="Bed offset (m)" rationale={offsetReason} value={offset}
            edit={value => edit({ ...draft, type: 'periodic', offset: value })} />
          <p className="editor-note">
            {oppositeSegments.length === 1 && boundaryType(oppositeSegments[0]!.condition) === 'periodic'
              ? `${edgeNames[opposite]} pairs with this edge and uses the opposite offset.`
              : `Applying this change also sets ${edgeNames[opposite].toLowerCase()} to Periodic, with the opposite offset.`}
          </p>
        </>}
        {draft && currentType !== 'periodic' && originalType === 'periodic' && opposite &&
          <p className="editor-note">Applying this change also sets {edgeNames[opposite].toLowerCase()} to Mirror wall.</p>}
        {draft && <ConditionActions label="Apply boundary" focusId={`${id}-type`} error={error} discard={discard} apply={() => apply(() => {
          if (oppositeSegments.length > 1 && (draft.type === 'periodic' || originalType === 'periodic')) {
            throw new Error('The opposite edge has multiple segments. Use the advanced study editor to define the periodic pair.')
          }
          change(updateBoundary(study, edge, segment, readBoundary(draft, segment?.condition, dryDepth)))
        })} />}
      </>}
    </div>}
  </section>
}
