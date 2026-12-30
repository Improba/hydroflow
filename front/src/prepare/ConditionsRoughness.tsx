import { useMemo, useState } from 'react'
import type { Study } from '../studio/api.ts'
import { ConditionActions, ConditionField, ConditionNumber, prefilled, useConditionsDraft } from './ConditionsFields.tsx'
import { formatGrid, roughnessDraft, updateManning } from './conditions-model.ts'
import type { ManningDraft, Roughness, RoughnessDraft } from './conditions-model.ts'

function RoughnessFields({ id, name, value, original, edit }: {
  id: string
  name: string
  value: RoughnessDraft
  original?: Roughness
  edit: (value: RoughnessDraft) => void
}) {
  const numberId = `${id}-n`
  const sourceId = `${id}-source`
  const numberReason = original && value.n === String(original.n) ? 'The study supplies this coefficient. Its source is shown below.' : undefined
  const sourceReason = original && value.source === original.source ? 'The study records this citation or assumption.' : undefined

  return <>
    <ConditionNumber id={numberId} label={<>{name}Manning n (s/m<sup>1/3</sup>)</>}
      value={value.n} rationale={numberReason} edit={n => edit({ ...value, n })} />
    <ConditionField id={sourceId} label={`${name}Roughness source`} rationale={sourceReason}>
      <input id={sourceId} type="text" value={value.source} placeholder="Citation or documented assumption"
        onChange={event => edit({ ...value, source: event.target.value })} {...prefilled(sourceId, sourceReason)} />
    </ConditionField>
  </>
}

const modeReasons = {
  off: 'The study omits Manning friction, so the bed exerts no friction in the solver.',
  uniform: 'The default coefficient applies across the entire grid.',
  zoned: 'Cell IDs determine where roughness overrides apply.',
} as const

export function ConditionsRoughness({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
  const { draft, error, edit, discard, apply } = useConditionsDraft<ManningDraft>(onPending)
  const [gridOpen, setGridOpen] = useState(false)
  const friction = 'manning' in study.numerics ? study.numerics.manning : undefined
  const originalMode = !friction ? 'off' : friction.zone_ids.length || friction.zones.length ? 'zoned' : 'uniform'
  const mode = draft?.mode ?? originalMode
  const zones = draft?.zones ?? friction?.zones.map(roughnessDraft) ?? []
  const originalIds = friction?.zone_ids
  const { columns, rows, row_order } = study.domain.grid
  const originalGrid = useMemo(() => gridOpen && originalIds ? formatGrid(originalIds, columns) : '', [gridOpen, originalIds, columns])
  const grid = draft?.grid ?? originalGrid
  const modeId = 'conditions-friction-mode'
  const gridId = 'conditions-zone-ids'
  const modeReason = mode === originalMode ? modeReasons[originalMode] : undefined
  const gridReason = grid && grid === originalGrid ? 'The study supplies these assignments in grid storage order.' : undefined

  return <section className="editor-group conditions-roughness">
    <h4>Bed friction</h4>
    <ConditionField id={modeId} label="Manning friction" rationale={modeReason}>
      <select id={modeId} value={mode} {...prefilled(modeId, modeReason)}
        onChange={event => edit({ ...draft, mode: event.target.value as ManningDraft['mode'] })}>
        <option value="off">Frictionless</option>
        <option value="uniform">Uniform roughness</option>
        <option value="zoned">Zonal roughness</option>
      </select>
    </ConditionField>
    {mode === 'off' && draft && <p className="editor-note">Applying frictionless flow removes the stored coefficients and zone assignments.</p>}
    {mode === 'uniform' && originalMode === 'zoned' &&
      <p className="editor-note">Applying uniform roughness removes the zone overrides and uses only the default coefficient.</p>}
    {mode !== 'off' && <RoughnessFields id="conditions-manning" name="" original={friction?.default}
      value={draft?.base ?? roughnessDraft(friction?.default)} edit={base => edit({ ...draft, mode, base })} />}
    {mode === 'zoned' && <div className="conditions-zones">
      {zones.map((zone, index) => <details className="conditions-advanced" key={index}>
        <summary>Zone {index + 1} {zone.n && <span>· n {zone.n}</span>}</summary>
        <RoughnessFields id={`conditions-zone-${index + 1}`} name={`Zone ${index + 1} `} original={friction?.zones[index]}
          value={zone} edit={next => edit({
            ...draft, mode, zones: zones.map((item, position) => position === index ? next : item),
          })} />
      </details>)}
      <div className="conditions-inline-actions">
        <button type="button" className="button" onClick={() => edit({ ...draft, mode, zones: [...zones, roughnessDraft()] })}>Add zone</button>
        {zones.length > 0 && <button type="button" className="button"
          onClick={() => edit({ ...draft, mode, zones: zones.slice(0, -1) })}>Remove last zone</button>}
      </div>
      <p className="editor-note">Zone ID 0 uses the default roughness. IDs 1 to {zones.length || 'the number of overrides'} use the listed zones.</p>
      {gridOpen ? <ConditionField id={gridId} label="Zone ID grid" rationale={gridReason || undefined}>
        <textarea id={gridId} rows={4} value={grid} spellCheck={false} {...prefilled(gridId, gridReason || undefined)}
          aria-describedby={`${gridId}-help${gridReason ? ` ${gridId}-reason` : ''}`}
          onChange={event => edit({ ...draft, mode, grid: event.target.value })} />
        <small className="editor-note" id={`${gridId}-help`}>
          {rows} rows of {columns} whole numbers, comma or space separated. Start at the {row_order === 'north_to_south' ? 'north' : 'south'} edge. Each row runs west to east.
        </small>
      </ConditionField> : <button type="button" className="button" onClick={() => setGridOpen(true)}>Edit zone ID grid</button>}
    </div>}
    {draft && <ConditionActions label="Apply roughness" focusId={modeId} error={error} discard={discard}
      apply={() => apply(() => change(updateManning(study, draft)))} />}
  </section>
}
