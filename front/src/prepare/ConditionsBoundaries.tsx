import { useState } from 'react'
import type { Study } from '../studio/api.ts'
import { ConditionActions, ConditionField, ConditionNumber, prefilled, useConditionsDraft } from './ConditionsFields.tsx'
import { ConditionsSignal } from './ConditionsSignals.tsx'
import { boundarySignals, boundaryType, boundaryTypes, edgeNames, edges, oppositeEdge, readBoundary, signalDraft, updateBoundary } from './conditions-model.ts'
import type { BoundaryDraft, BoundaryType, Edge, Segment, Signal } from './conditions-model.ts'

const reasons: Record<BoundaryType, string> = {
  wall: 'A mirror wall blocks flow across this edge.',
  open: 'The diagnostic study marks this segment as open.',
  outflow: 'The solver copies the interior state at the edge.',
  level: 'The study prescribes the water-surface elevation at this edge.',
  discharge: 'The study prescribes inward discharge per unit width.',
  supercritical_inflow: 'The study prescribes both inlet depth and inward discharge.',
  periodic: 'This edge connects to its opposite.',
}

const hydraulicTypes: BoundaryType[] = ['wall', 'outflow', 'level', 'discharge', 'supercritical_inflow', 'periodic']
const dummyTypes: BoundaryType[] = ['wall', 'open']
const signalFields = {
  stage: { label: 'Water level', unit: 'm', help: 'The elevation uses the same vertical datum as the bed.' },
  depth: { label: 'Inlet depth', unit: 'm', help: 'Inlet depth must exceed the solver’s dry-depth threshold.' },
  inflow: { label: 'Inflow', unit: 'm²/s', help: 'Positive values represent discharge into the study per metre of boundary.' },
  tangent: { label: 'Tangential velocity', unit: 'm/s', help: '' },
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
  const originalType = segment ? boundaryType(segment.condition) : undefined
  const currentType = draft?.type ?? originalType ?? ''
  const label = edge ? edgeNames[edge] : ''
  const id = `conditions-${edge}`
  const opposite = edge ? oppositeEdge[edge] : undefined
  const oppositeSegments = boundaries.filter(segment => segment.edge === opposite)
  const current = boundarySignals(segment?.condition)
  const modeReason = currentType && currentType === originalType ? reasons[currentType] : undefined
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
      help={field === 'tangent' ? 'Zero prescribes no motion along the edge.' : meta.help}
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
      {hydraulic && segments.length > 1 ? <p className="editor-error">
        The {label.toLowerCase()} edge has {segments.length} segments. Use the advanced study editor to provide one full segment for this edge.
      </p> : <>
        {segments.length > 1 && <ConditionField id={`${id}-segment`} label={`${label} segment`}>
          <select id={`${id}-segment`} value={position} disabled={draft !== undefined}
            onChange={event => setPosition(Number(event.target.value))}>
            {segments.map((item, index) => <option value={index} key={item.start_index}>
              Cells {item.start_index + 1} to {item.end_index_exclusive}
            </option>)}
          </select>
        </ConditionField>}
        <ConditionField id={`${id}-type`} label={`${label} boundary`} rationale={modeReason}>
          <select id={`${id}-type`} value={currentType} {...prefilled(`${id}-type`, modeReason)}
            onChange={event => {
              const type = event.target.value as BoundaryType
              edit({ ...draft, type })
            }}>
            {!currentType && <option value="" disabled>Choose a boundary condition</option>}
            {(hydraulic ? hydraulicTypes : dummyTypes).map(type => <option value={type} key={type}>
              {boundaryTypes[type]}
            </option>)}
          </select>
        </ConditionField>
        {currentType && !modeReason && <p className="editor-note">{reasons[currentType]}</p>}
        {currentType === 'level' && showSignal('stage', current.stage)}
        {(currentType === 'discharge' || currentType === 'supercritical_inflow') && <>
          {currentType === 'supercritical_inflow' && showSignal('depth', current.depth)}
          {showSignal('inflow', current.inflow)}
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
