import { useMemo, useState } from 'react'
import { exact, t } from '../lang/index.ts'
import type { Study } from '../studio/api.ts'
import { ConditionActions, ConditionField, ConditionNumber, prefilled, useConditionsDraft } from './ConditionsFields.tsx'
import { formatGrid, initialFields, updateInitialWater } from './conditions-model.ts'
import type { WaterDraft, WaterField } from './conditions-model.ts'

function InitialField({ field, values, rows, columns, northFirst, draft, edit }: {
  field: WaterField
  values?: number[]
  rows: number
  columns: number
  northFirst: boolean
  draft?: NonNullable<WaterDraft[WaterField]>
  edit: (next: NonNullable<WaterDraft[WaterField]>) => void
}) {
  const { water: s, input, withUnit, gridHelp } = t().conditions
  const label = s.labels[field]
  const [gridOpen, setGridOpen] = useState(false)
  const first = values?.[0]
  const uniform = useMemo(() => !values || values.every(value => Object.is(value, first)), [values, first])
  const meta = initialFields[field]
  const id = `conditions-${meta.id}`
  const modeId = `${id}-mode`
  const valueId = `${id}-value`
  const gridId = `${id}-grid`
  const originalMode = uniform ? 'uniform' : 'grid'
  const originalValue = uniform ? exact(first ?? 0) : ''
  const mode = draft?.mode ?? originalMode
  const inspectGrid = gridOpen || draft?.mode === 'grid'
  const originalGrid = useMemo(() => inspectGrid && values ? formatGrid(values, columns) : '', [inspectGrid, values, columns])
  const modeReason = mode === originalMode
    ? mode === 'uniform' ? s.oneValue : s.eachCell
    : undefined
  const valueText = draft?.text ?? originalValue
  const valueReason = valueText && valueText === originalValue
    ? first === undefined ? s.rest[field] : s.suppliedValue
    : undefined
  const gridText = draft?.text ?? originalGrid
  const gridReason = gridText && gridText === originalGrid ? s.suppliedCells : undefined

  function chooseMode(next: 'uniform' | 'grid') {
    if (next === 'uniform') {
      edit({ mode: next, text: originalValue })
    } else {
      edit({ mode: next, text: values ? formatGrid(values, columns) : '' })
    }
  }

  return <div className="conditions-initial-field">
    <ConditionField id={modeId} label={input(label)} rationale={modeReason}>
      <select id={modeId} value={mode} {...prefilled(modeId, modeReason)}
        onChange={event => chooseMode(event.target.value as 'uniform' | 'grid')}>
        <option value="uniform">{s.uniform}</option>
        <option value="grid">{s.grid}</option>
      </select>
    </ConditionField>
    {mode === 'uniform' ? <ConditionNumber id={valueId} label={withUnit(label, meta.unit)}
      value={valueText} rationale={valueReason || undefined} edit={text => edit({ mode, text })} />
      : inspectGrid ? <ConditionField id={gridId} label={s.gridLabel(label, meta.unit)} rationale={gridReason || undefined}>
        <textarea id={gridId} rows={4} spellCheck={false} value={gridText} {...prefilled(gridId, gridReason || undefined)}
          aria-describedby={`${gridId}-help${gridReason ? ` ${gridId}-reason` : ''}`}
          onChange={event => edit({ mode, text: event.target.value })} />
        <small id={`${gridId}-help`} className="editor-note">
          {gridHelp(rows, columns, false, northFirst)}
        </small>
      </ConditionField> : <button type="button" className="button" onClick={() => setGridOpen(true)}>{s.editGrid(label)}</button>}
  </div>
}

export function ConditionsInitial({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
  const { water: s } = t().conditions
  const { draft, error, edit, discard, apply } = useConditionsDraft<WaterDraft>(onPending)
  const { initial } = study.conditions
  const { rows, columns, row_order } = study.domain.grid

  function renderField(field: WaterField) {
    return <InitialField field={field} values={initial?.[field]} rows={rows} columns={columns}
      northFirst={row_order === 'north_to_south'} draft={draft?.[field]} edit={next => edit({ ...draft, [field]: next })} />
  }

  return <section className="editor-group conditions-initial">
    <h4>{s.title}</h4>
    {!initial && <p className="editor-note">{s.missing}</p>}
    {renderField('depth_m')}
    <details className="conditions-advanced">
      <summary>{s.more}</summary>
      <p className="editor-note">{s.positive}</p>
      {renderField('qx_m2_s')}
      {renderField('qy_m2_s')}
    </details>
    {draft && <ConditionActions label={s.apply} focusId="conditions-depth-mode" error={error} discard={discard}
      apply={() => apply(() => change(updateInitialWater(study, draft)))} />}
    {!initial && !draft && <button type="button" className="button" onClick={() => change(updateInitialWater(study, {}))}>
      {s.dry}
    </button>}
  </section>
}
