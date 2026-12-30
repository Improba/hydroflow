import { useMemo, useState } from 'react'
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
  const [gridOpen, setGridOpen] = useState(false)
  const first = values?.[0]
  const uniform = useMemo(() => !values || values.every(value => Object.is(value, first)), [values, first])
  const meta = initialFields[field]
  const id = `conditions-${meta.id}`
  const modeId = `${id}-mode`
  const valueId = `${id}-value`
  const gridId = `${id}-grid`
  const originalMode = uniform ? 'uniform' : 'grid'
  const originalValue = uniform ? String(first ?? 0) : ''
  const mode = draft?.mode ?? originalMode
  const inspectGrid = gridOpen || draft?.mode === 'grid'
  const originalGrid = useMemo(() => inspectGrid && values ? formatGrid(values, columns) : '', [inspectGrid, values, columns])
  const modeReason = mode === originalMode
    ? mode === 'uniform' ? 'One value applies to every grid cell.' : 'The study supplies a value for each grid cell.'
    : undefined
  const valueText = draft?.text ?? originalValue
  const valueReason = valueText && valueText === originalValue
    ? first === undefined ? meta.rest : 'The study supplies this uniform value.'
    : undefined
  const gridText = draft?.text ?? originalGrid
  const gridReason = gridText && gridText === originalGrid ? 'The study supplies these cell values.' : undefined

  function chooseMode(next: 'uniform' | 'grid') {
    if (next === 'uniform') {
      edit({ mode: next, text: originalValue })
    } else {
      edit({ mode: next, text: values ? formatGrid(values, columns) : '' })
    }
  }

  return <div className="conditions-initial-field">
    <ConditionField id={modeId} label={`${meta.label} input`} rationale={modeReason}>
      <select id={modeId} value={mode} {...prefilled(modeId, modeReason)}
        onChange={event => chooseMode(event.target.value as 'uniform' | 'grid')}>
        <option value="uniform">Uniform</option>
        <option value="grid">Per-cell grid</option>
      </select>
    </ConditionField>
    {mode === 'uniform' ? <ConditionNumber id={valueId} label={`${meta.label} (${meta.unit})`}
      value={valueText} rationale={valueReason || undefined} edit={text => edit({ mode, text })} />
      : inspectGrid ? <ConditionField id={gridId} label={`${meta.label} grid (${meta.unit})`} rationale={gridReason || undefined}>
        <textarea id={gridId} rows={4} spellCheck={false} value={gridText} {...prefilled(gridId, gridReason || undefined)}
          aria-describedby={`${gridId}-help${gridReason ? ` ${gridId}-reason` : ''}`}
          onChange={event => edit({ mode, text: event.target.value })} />
        <small id={`${gridId}-help`} className="editor-note">
          {rows} rows of {columns} values, comma or space separated. Start at the {northFirst ? 'north' : 'south'} edge. Each row runs west to east.
        </small>
      </ConditionField> : <button type="button" className="button" onClick={() => setGridOpen(true)}>Edit {meta.label.toLowerCase()} grid</button>}
  </div>
}

export function ConditionsInitial({ study, change, onPending }: {
  study: Study
  change: (next: Study) => void
  onPending: (pending: boolean) => void
}) {
  const { draft, error, edit, discard, apply } = useConditionsDraft<WaterDraft>(onPending)
  const { initial } = study.conditions
  const { rows, columns, row_order } = study.domain.grid

  function renderField(field: WaterField) {
    return <InitialField field={field} values={initial?.[field]} rows={rows} columns={columns}
      northFirst={row_order === 'north_to_south'} draft={draft?.[field]} edit={next => edit({ ...draft, [field]: next })} />
  }

  return <section className="editor-group conditions-initial">
    <h4>Initial water</h4>
    {!initial && <p className="editor-note">Initial water is missing. Apply the dry, still defaults or prescribe water depth and discharge.</p>}
    {renderField('depth_m')}
    <details className="conditions-advanced">
      <summary>Initial discharge</summary>
      <p className="editor-note">Discharge per unit width is positive towards the east or north.</p>
      {renderField('qx_m2_s')}
      {renderField('qy_m2_s')}
    </details>
    {draft && <ConditionActions label="Apply initial water" focusId="conditions-depth-mode" error={error} discard={discard}
      apply={() => apply(() => change(updateInitialWater(study, draft)))} />}
    {!initial && !draft && <button type="button" className="button" onClick={() => change(updateInitialWater(study, {}))}>
      Apply dry initial water
    </button>}
  </section>
}
