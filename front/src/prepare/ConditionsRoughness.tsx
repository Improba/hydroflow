import { useMemo, useState } from 'react'
import { t } from '../lang/index.ts'
import { readDecimal } from '../studio/grid.ts'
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
  const s = t().conditions.roughness
  const numberId = `${id}-n`
  const sourceId = `${id}-source`
  const numberReason = original && readDecimal(value.n) === original.n ? s.suppliedN : undefined
  const sourceReason = original && value.source === original.source ? s.suppliedSource : undefined

  return <>
    <ConditionNumber id={numberId} label={<>{s.manning(name)} (s/m<sup>1/3</sup>)</>}
      value={value.n} rationale={numberReason} edit={n => edit({ ...value, n })} />
    <ConditionField id={sourceId} label={s.source(name)} rationale={sourceReason}>
      <input id={sourceId} type="text" value={value.source} placeholder={s.placeholder}
        onChange={event => edit({ ...value, source: event.target.value })} {...prefilled(sourceId, sourceReason)} />
    </ConditionField>
  </>
}

export function ConditionsRoughness({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
  const { roughness: s, gridHelp } = t().conditions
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
  const modeReason = mode === originalMode ? s.reasons[originalMode] : undefined
  const gridReason = grid && grid === originalGrid ? s.suppliedGrid : undefined

  return <section className="editor-group conditions-roughness">
    <h4>{s.title}</h4>
    <ConditionField id={modeId} label={s.mode} rationale={modeReason}>
      <select id={modeId} value={mode} {...prefilled(modeId, modeReason)}
        onChange={event => edit({ ...draft, mode: event.target.value as ManningDraft['mode'] })}>
        <option value="off">{s.off}</option>
        <option value="uniform">{s.uniform}</option>
        <option value="zoned">{s.zoned}</option>
      </select>
    </ConditionField>
    {mode === 'off' && draft && <p className="editor-note">{s.willRemove}</p>}
    {mode === 'uniform' && originalMode === 'zoned' &&
      <p className="editor-note">{s.willFlatten}</p>}
    {mode !== 'off' && <RoughnessFields id="conditions-manning" name="" original={friction?.default}
      value={draft?.base ?? roughnessDraft(friction?.default)} edit={base => edit({ ...draft, mode, base })} />}
    {mode === 'zoned' && <div className="conditions-zones">
      {zones.map((zone, index) => <details className="conditions-advanced" key={index}>
        <summary>{s.zone(index + 1)} {zone.n && <span>· n {zone.n}</span>}</summary>
        <RoughnessFields id={`conditions-zone-${index + 1}`} name={s.zone(index + 1)} original={friction?.zones[index]}
          value={zone} edit={next => edit({
            ...draft, mode, zones: zones.map((item, position) => position === index ? next : item),
          })} />
      </details>)}
      <div className="conditions-inline-actions">
        <button type="button" className="button" onClick={() => edit({ ...draft, mode, zones: [...zones, roughnessDraft()] })}>{s.add}</button>
        {zones.length > 0 && <button type="button" className="button"
          onClick={() => edit({ ...draft, mode, zones: zones.slice(0, -1) })}>{s.remove}</button>}
      </div>
      <p className="editor-note">{s.ids(zones.length)}</p>
      {gridOpen ? <ConditionField id={gridId} label={s.grid} rationale={gridReason || undefined}>
        <textarea id={gridId} rows={4} value={grid} spellCheck={false} {...prefilled(gridId, gridReason || undefined)}
          aria-describedby={`${gridId}-help${gridReason ? ` ${gridId}-reason` : ''}`}
          onChange={event => edit({ ...draft, mode, grid: event.target.value })} />
        <small className="editor-note" id={`${gridId}-help`}>
          {gridHelp(rows, columns, true, row_order === 'north_to_south')}
        </small>
      </ConditionField> : <button type="button" className="button" onClick={() => setGridOpen(true)}>{s.editGrid}</button>}
    </div>}
    {draft && <ConditionActions label={s.apply} focusId={modeId} error={error} discard={discard}
      apply={() => apply(() => change(updateManning(study, draft)))} />}
  </section>
}
