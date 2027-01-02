import { Fragment, memo, useMemo, useState, useSyncExternalStore } from 'react'
import { exact, subscribe, t } from '../lang/index.ts'
import type { Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { coordinates, differingAssumptions, entryAt, humanName, previewIndices, record } from './assumptions.ts'
import type { ListChange } from './assumptions.ts'
import { sameValue } from './model.ts'
import type { Pair } from './model.ts'

const pageSize = 12

function Pagination({ page, count, label, choose }: { page: number; count: number; label: string; choose: (page: number) => void }) {
  const s = t().comparison.assumptions
  const max = Math.ceil(count / pageSize)
  if (max < 2) return null
  return <div className="assumption-pager" role="group" aria-label={label}>
    <button className="button" type="button" disabled={page === 0} onClick={() => choose(page - 1)}>{s.previous}</button>
    <form onSubmit={event => {
      event.preventDefault()
      const requested = Number(new FormData(event.currentTarget).get('page'))
      if (Number.isInteger(requested) && requested >= 1 && requested <= max) choose(requested - 1)
    }}>
      <label>{s.page} <input key={page} name="page" type="number" min={1} max={max} defaultValue={page + 1}
        aria-label={s.pageFor(label)} required /> {s.pageOf(number(max))}</label>
      <button className="button" type="submit">{s.go}</button>
    </form>
    <button className="button" type="button" disabled={page + 1 === max} onClick={() => choose(page + 1)}>{s.next}</button>
    <span role="status">{s.shown(number(page * pageSize + 1), number(Math.min((page + 1) * pageSize, count)), number(count))}</span>
  </div>
}

function Entries({ values }: { values: unknown[] }) {
  const s = t().comparison.assumptions
  const [open, setOpen] = useState(false)
  const [page, choose] = useState(0)
  return <details onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{s.entries(values.length, number(values.length))}</summary>
    {open && <>
      <ol className="assumption-entries" start={page * pageSize + 1}>
        {values.slice(page * pageSize, (page + 1) * pageSize).map((value, i) => <li key={i}><Value value={value} /></li>)}
      </ol>
      <Pagination page={page} count={values.length} label={s.recordedEntries} choose={choose} />
    </>}
  </details>
}

function Value({ value, unit, mask }: { value: unknown; unit?: string; mask?: boolean }) {
  const s = t().comparison.assumptions
  if (value === undefined || value === null) return s.noneRecorded
  if (typeof value === 'boolean') return mask ? value ? s.excluded : s.clear : value ? s.yes : s.no
  if (typeof value === 'number') return <span title={String(value)}>{exact(value)}{unit && ` ${unit}`}</span>
  if (typeof value === 'string') return value
  if (Array.isArray(value)) return value.length ? <Entries values={value} /> : s.noEntries
  const fields = record(value)
  if (!fields) return t().common.unavailable
  if (typeof fields.time_s === 'number' && typeof fields.value === 'number') {
    return t().common.at(`${exact(fields.value)}${unit ? ` ${unit}` : ''}`, exact(fields.time_s))
  }
  return <dl className="assumption-facts">{Object.entries(fields).map(([field, item]) =>
    <div key={field}><dt>{humanName(field)}</dt><dd><Value value={item} /></dd></div>)}</dl>
}

type Mask = NonNullable<Study['domain']['exclusion_mask']>

function MaskValue({ mask }: { mask?: Mask }) {
  const excluded = useMemo(() => mask?.excluded.reduce((count, item) => count + Number(item), 0) ?? 0, [mask])
  const s = t().comparison.assumptions
  if (!mask) return t().common.mask.missing_mask
  const { registration, provenance } = mask
  return <div className="assumption-mask">
    <strong>{registration.kind === 'registered' ? s.registered : s.unverified}</strong>
    <p>{s.cellsExcluded(number(excluded), number(mask.excluded.length))}</p>
    <details>
      <summary>{s.maskDetails}</summary>
      <dl className="assumption-facts">
        <div><dt>{s.source}</dt><dd>{provenance.source}</dd></div>
        <div><dt>{s.description}</dt><dd>{provenance.description}</dd></div>
        {provenance.source_sha256 && <div><dt>{s.sourceDigest}</dt><dd>{provenance.source_sha256}</dd></div>}
        {registration.kind === 'unverified' ? <div><dt>{s.reason}</dt><dd>{registration.reason}</dd></div>
          : <><div><dt>{s.crs}</dt><dd>EPSG:{registration.projected_crs.epsg}</dd></div>
            <div><dt>{s.grid}</dt><dd><Value value={registration.grid} /></dd></div></>}
      </dl>
    </details>
  </div>
}

function ChangeRows({ change, studies, indices, preview }: {
  change: ListChange; studies: Pair<Study>; indices: readonly number[]; preview?: boolean
}) {
  const { assumptions: s, run } = t().comparison
  const [studyA, studyB] = studies
  const aligned = sameValue(studyA.domain.grid, studyB.domain.grid)
    && sameValue(studyA.domain.projected_crs, studyB.domain.projected_crs)
  const mask = change.path === 'domain.exclusion_mask.excluded'
  return <table className="assumption-list" aria-label={preview ? s.preview(change.label) : s.changes(change.label)}
    data-testid={preview ? 'assumption-change-preview' : 'assumption-change-list'}>
    <thead><tr><th scope="col">{change.cell ? s.location : s.entry}</th><th scope="col">{run('A')}</th><th scope="col">{run('B')}</th></tr></thead>
    <tbody>{indices.map(index => {
      const a = entryAt(change.left, index)
      const b = entryAt(change.right, index)
      const placeA = change.cell ? coordinates(studyA, index) : null
      const placeB = change.cell ? coordinates(studyB, index) : null
      const place = aligned ? placeA ?? placeB : null
      return <tr key={index} data-entry={index}>
        <th scope="row" aria-label={place?.label} aria-description={place?.centre}>
          {place?.label ?? (change.cell ? s.storedCell(number(index + 1)) : s.oneEntry(number(index + 1)))}
          {place && <small>{place.centre}</small>}</th>
        <td data-side="a" data-value={typeof a === 'number' ? a : undefined}>
          {a !== undefined && !aligned && placeA && <small>{placeA.label} · {placeA.centre}</small>}
          <Value value={a} unit={change.unit} mask={mask} />
        </td>
        <td data-side="b" data-value={typeof b === 'number' ? b : undefined}>
          {b !== undefined && !aligned && placeB && <small>{placeB.label} · {placeB.centre}</small>}
          <Value value={b} unit={change.unit} mask={mask} />
        </td>
      </tr>
    })}</tbody>
  </table>
}

function ListDetails({ change, studies }: { change: ListChange; studies: Pair<Study> }) {
  const s = t().comparison.assumptions
  const count = change.indices.length
  const [open, setOpen] = useState(false)
  const [page, choose] = useState(0)
  const preview = useMemo(() => count > 4 ? previewIndices(change) : [], [change, count])
  if (count === 0) return null
  const what = (change.cell ? s.cells : s.entries)(count, number(count))
  return <tr className="assumption-details"><td colSpan={3} data-list={change.path}>
    {count <= 4 ? <ChangeRows change={change} studies={studies} indices={change.indices} /> : <>
      {!open && <div className="assumption-preview">
        <p>{s.twoOf(what)}</p>
        <ChangeRows change={change} studies={studies} indices={preview} preview />
      </div>}
      <details onToggle={event => setOpen(event.currentTarget.open)}>
        <summary>{s.inspect(what)}</summary>
        {open && <>
          <ChangeRows change={change} studies={studies} indices={change.indices.slice(page * pageSize, (page + 1) * pageSize)} />
          <Pagination page={page} count={count} label={change.label} choose={choose} />
        </>}
      </details>
    </>}
  </td></tr>
}

function ListSummary({ value, change }: { value: unknown; change: ListChange }) {
  if (!Array.isArray(value)) return <Value value={value} unit={change.unit} />
  const s = t().comparison.assumptions
  return s.recorded((change.cell ? s.cells : s.entries)(value.length, number(value.length)))
}

export const Assumptions = memo(function Assumptions({ left, right }: { left: Study; right: Study }) {
  // The memo would otherwise keep the previous language.
  const { comparison } = useSyncExternalStore(subscribe, t)
  const { assumptions: s, run } = comparison
  const changes = useMemo(() => comparison && differingAssumptions(left, right), [left, right, comparison])
  const [page, choose] = useState(0)
  return <section className="surface" aria-labelledby="assumptions-title">
    <div className="panel-heading"><h2 id="assumptions-title">{s.title}</h2></div>
    {changes.length ? <div className="comparison-table assumption-table" role="region" aria-label={s.title} tabIndex={0}>
      <table data-testid="assumption-differences" aria-labelledby="assumptions-title">
        <thead><tr><th scope="col">{s.setting}</th><th scope="col">{run('A')}</th><th scope="col">{run('B')}</th></tr></thead>
        <tbody>{changes.slice(page * pageSize, (page + 1) * pageSize).map(change => <Fragment key={change.path}>
          <tr data-setting={change.path}>
            <th scope="row" aria-label={change.unit ? `${change.label} (${change.unit})` : change.label}
              aria-describedby={change.kind === 'list' ? `assumption-count-${change.path}` : undefined}>
              {change.label}{change.unit && ` (${change.unit})`}
              {change.kind === 'list' && <small id={`assumption-count-${change.path}`}>{
                s.changed(change.indices.length, (change.cell ? s.cells : s.entries)(change.indices.length, number(change.indices.length)))
              }</small>}
            </th>
            {([change.left, change.right] as const).map((value, index) => <td key={index}>
              {change.kind === 'list' ? <ListSummary value={value} change={change} />
                : change.kind === 'mask' ? <MaskValue mask={value as Mask | undefined} />
                  : <Value value={value} unit={change.sideUnits?.[index] ?? change.unit} />}
            </td>)}
          </tr>
          {change.kind === 'list' && <ListDetails change={change} studies={[left, right]} />}
        </Fragment>)}</tbody>
      </table>
      <Pagination page={page} count={changes.length} label={s.title} choose={choose} />
    </div> : <p className="comparison-note">{s.match}</p>}
  </section>
})
