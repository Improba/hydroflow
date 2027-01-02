import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { exact, isCode, message, plain, t as texts, wholeDuration } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import { inspectTerrain } from '../prepare/terrain-api.ts'
import { errorMessage } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { groundSize, outside, readValue, tooLarge, without } from './draft.ts'
import type { ChosenGround, Entry, Field, StepName } from './draft.ts'
import { readCurve, typedCurve } from './curve.ts'
import { CurveInput } from './CurveInput.tsx'
import { Box, Choice, Problem, useDraft, Value } from './fields.tsx'

function GroundFile({ done }: { done: () => void }) {
  const { session, view } = useDraft()
  const t = texts().draft.ground
  const [chosen, setChosen] = useState(false)
  const [vertical, setVertical] = useState(false)
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  // A file chosen and not read yet leaves with this form.
  useEffect(() => () => { if (session.entries.terrain && !session.entries.terrain.value) session.discard('terrain') }, [session])
  async function use(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    const [source, licence, source_date, evidence] = ['source', 'licence', 'date', 'vertical'].map(name => String(values.get(name) ?? '').trim())
    setBusy(true)
    setProblem('')
    try {
      const options = { source: source!, licence: licence!, source_date: source_date!, ...(evidence ? { vertical_reference: { epsg: 5720, evidence } } : {}) }
      const { artefact_sha256 } = await inspectTerrain(values.get('file') as File, options, new AbortController().signal, () => undefined)
      if (await session.choose({ artefact_sha256 }) || session.warning) done()
    } catch (error) {
      const reason = errorMessage(error)
      if (isCode(reason, 'terrain_vertical_missing')) setVertical(true)
      else setProblem(reason)
    } finally {
      setBusy(false)
    }
  }
  return <form className="draft-answer" onSubmit={event => void use(event)}>
    <label className="editor-field"><span>{t.file}</span>
      <input name="file" id="answer-terrain" type="file" accept=".tif,.tiff,.zip,image/tiff,application/zip" required
        onChange={event => { setChosen(!!event.currentTarget.files?.length); session.enter('terrain', { typed: {} }); setVertical(false); setProblem('') }} /><small>{t.fileHint}</small></label>
    {chosen && <>
      <label className="editor-field"><span>{t.source}</span><input name="source" required maxLength={160} /></label>
      <label className="editor-field"><span>{t.licence}</span><input name="licence" required maxLength={160} /></label>
      <label className="editor-field"><span>{t.date}</span><input name="date" required maxLength={10} /><small>{t.dateHint}</small></label>
      {vertical && <label className="editor-field"><span>{t.vertical}</span>
        <span className="editor-error" role="alert">{t.verticalNote}</span><input name="vertical" autoFocus required maxLength={160} /></label>}
      {problem && <p className="editor-error" role="alert">{plain(problem)}</p>}
      <div className="draft-actions"><button type="submit" className="button primary" disabled={busy}>{busy ? t.reading : t.use}</button></div>
    </>}
    {view?.answers.terrain && <button type="button" className="button" onClick={done}>{t.keep}</button>}
    <Problem answer="terrain" />
  </form>
}

const sides = [['west', 'min_easting_m'], ['east', 'max_easting_m'], ['south', 'min_northing_m'], ['north', 'max_northing_m']] as const

/** Limits typed by the person. The server brings them to whole cells. */
function Part({ chosen }: { chosen: ChosenGround }) {
  const { session, view, aim, setAim } = useDraft()
  const t = texts().draft.ground
  const [typed, setTyped] = useState<Partial<Record<typeof sides[number][0], string>>>({})
  const [problem, setProblem] = useState('')
  const { extent } = view!.ground!
  async function keep(event: FormEvent) {
    event.preventDefault()
    const area = { ...extent }
    for (const [side, limit] of sides) {
      const { value, wrong } = typed[side] === undefined ? { value: extent[limit] } : readValue(typed[side])
      if (typeof value !== 'number') return setProblem(wrong ?? message(of => of.draft.refused.incomplete(of.draft.ground[side])))
      area[limit] = value
    }
    setProblem('')
    if (await session.choose({ ...chosen, requested_extent: area })) setTyped({})
  }
  return <form className="draft-boxes" onSubmit={event => void keep(event)}>
    {!tooLarge(view!) && <button type="button" className="button" disabled={aim?.answer === 'terrain'} onClick={() => setAim({ answer: 'terrain' })}>{t.show}</button>}
    <small>{t.type}</small>
    <div className="draft-limits">{sides.map(([side, limit]) => <Box key={side} label={t[side]} value={typed[side] ?? String(extent[limit])}
      change={value => setTyped({ ...typed, [side]: value })} />)}</div>
    {problem && <p className="editor-error" role="alert">{plain(problem)}</p>}
    <button type="submit" className="button" disabled={session.busy}>{t.keepPart}</button>
  </form>
}

/** The cells and the part of the file that the study keeps. The server gives every size and limit. */
function Shape({ chosen }: { chosen: ChosenGround }) {
  const { session, view } = useDraft()
  const t = texts().draft.ground
  const { cell_sizes: fitting = [], cell_size_m: size, columns, rows, extent } = view!.ground!
  const large = tooLarge(view!)
  const { requested_extent: part, ...whole } = chosen
  const block = chosen.block_size ?? 1
  const sizes = large || fitting.some(item => item.cell_size_m === size) ? fitting : [{ block_size: block, cell_size_m: size, cells: columns * rows }, ...fitting]
  // Another size starts from the part shown, not from the one once asked.
  const shown = part ? { ...chosen, requested_extent: extent } : chosen
  const count = (next: number, cells: number) => part ? Math.floor(columns * block / next) * Math.floor(rows * block / next) : cells
  const cells = <div className="draft-boxes">
    <div className="draft-actions">{sizes.map(({ block_size, cell_size_m, cells }) => <button key={block_size} type="button" className="button"
      aria-pressed={!large && cell_size_m === size} title={t.count(number(count(block_size, cells)))} disabled={session.busy}
      onClick={() => void session.choose({ ...shown, block_size })}>{t.size(number(cell_size_m))}</button>)}</div>
    <small>{t.effect}</small>
  </div>
  if (session.warning) {
    const { ground, lost } = session.warning
    return <div className="draft-caution" role="alert"><p>{t.lost(lost.map(name => texts().draft.answers[name]).join(', '))}</p>
      <div className="draft-actions"><button type="button" className="button" onClick={() => void session.choose(ground, lost)}>{t.sure}</button>
        <button type="button" className="button primary" onClick={() => session.keepGround()}>{t.stay}</button></div></div>
  }
  return <>
    {large ? <><strong>{sizes.length ? t.large : t.long}</strong>{sizes.length ? cells : <Part chosen={chosen} />}</> : <>
      <details className="draft-more"><summary>{part && sizes[0] && sizes[0].cell_size_m < size ? t.finer : t.resize}</summary>{cells}</details>
      <details className="draft-more" open={view!.missing.some(item => item.answer === 'terrain')}><summary>{t.part}</summary><Part chosen={chosen} /></details></>}
    {part && <button type="button" className="button" disabled={session.busy} onClick={() => void session.choose(whole)}>{t.whole}</button>}
  </>
}

function Ground() {
  const { view } = useDraft()
  const [replacing, setReplacing] = useState(false)
  const t = texts().draft.ground
  const ground = view?.ground
  if (!ground || replacing) return <GroundFile done={() => setReplacing(false)} />
  const { min_easting_m: west, max_easting_m: east, min_northing_m: south, max_northing_m: north } = ground.extent
  const chosen = view.answers.terrain
  const heights = [ground.lowest_m, ground.highest_m].map(height => number(Number((height ?? 0).toFixed(1)))) as [string, string]
  return <>
    <div className="draft-answer"><p className="draft-fact">{t.facts(!!chosen?.requested_extent, ...groundSize(ground), ...heights)}
      {chosen?.requested_extent && <small>{t.limits(exact(west), exact(east), exact(south), exact(north))}</small>}</p>
      {chosen && <Shape chosen={chosen} />}
      <button type="button" className="button" id="answer-terrain" onClick={() => setReplacing(true)}>{t.replace}</button>
      <Problem answer="terrain" /></div>
    {!tooLarge(view) && <Choice answer="bed" legend={t.bed} options={[
      { kind: 'bathymetry', label: t.yes, fields: [{ name: 'source', label: of => of.draft.ground.bedSource, text: true }] },
      { kind: 'assumption', label: t.no, fields: [{ name: 'description', label: of => of.draft.ground.bedAssumption, hint: t.bedAssumptionHint, text: true }] },
    ]} />}
  </>
}

function Opening({ answer }: { answer: 'river' | 'outlet' }) {
  const { view, aim, setAim } = useDraft()
  const t = texts().draft.water
  const reach = view?.answers[answer]
  const open = view?.openings.find(item => item.answer === answer)
  const ground = view?.ground
  const ends = (edge: string) => {
    const [low, high] = edge === 'north' || edge === 'south' ? ['min_easting_m', 'max_easting_m'] as const : ['min_northing_m', 'max_northing_m'] as const
    return ground ? t.range(exact(ground.extent[low]), exact(ground.extent[high])) : ''
  }
  const fields: Field[] = [{ name: 'from_m', label: of => of.draft.water.from }, { name: 'to_m', label: of => of.draft.water.to }]
  return <div className="draft-answer">
    {reach && open && <p className="draft-fact" role="status">{t.opening(number(Math.abs(reach.to_m - reach.from_m)), number(open.width_m), number(ground!.cell_size_m), open.edge)}</p>}
    <button type="button" id={`answer-${answer}`} className={reach ? 'button' : 'button primary'} disabled={!ground || aim?.answer === answer}
      onClick={() => setAim({ answer })}>{reach ? t.again : t.show}</button>
    <Problem answer={answer} />
    <details className="draft-more"><summary>{t.typed}</summary>
      <Choice answer={answer} legend={t.edge} tag="edge" hint={ends}
        options={(['north', 'east', 'south', 'west'] as const).map(edge => ({ kind: edge, label: t.sides[edge], fields }))} />
    </details>
  </div>
}

function Water() {
  const { view } = useDraft()
  const t = texts().draft.water
  const level = (entry: Entry): Entry => ({ ...entry, kind: 'level', value: entry.value === undefined ? undefined : { kind: 'level', level_m: entry.value } })
  const outflow = view?.answers.outflow
  const levelName = (of: Texts) => of.draft.water.levelThere
  return <>
    <section><h3>{t.river}</h3>
      <Opening answer="river" />
      <CurveInput answer="discharge_m3_s" saved={view?.answers.discharge_m3_s} label={of => of.draft.water.discharge} hint={t.dischargeHint}
        steady={t.steady} varies={t.flood} />
      <details className="draft-more"><summary>{t.slopeBefore}</summary>
        <Value answer="river_slope" label={t.slopeBeforeField} hint={t.slopeBeforeHint} /></details>
    </section>
    <section><h3>{t.outlet}</h3>
      <Opening answer="outlet" />
      <Choice answer="outflow" legend={t.after} options={[
        { kind: 'slope', label: t.goesOn, fields: [{ name: 'slope', label: of => of.draft.water.slope, hint: t.slopeHint }] },
        { kind: 'free', label: t.free, fields: [] },
        { kind: 'level', label: t.known, fields: [], read: typed => level(readCurve(typed, levelName)),
          boxes: typedCurve(outflow?.kind === 'level' ? outflow.level_m : undefined), body: <CurveInput answer="outflow"
          saved={outflow?.kind === 'level' ? outflow.level_m : undefined} label={levelName} hint={t.levelThereHint} steady={t.levelSteady} varies={t.levelVaries} wrap={level} /> },
      ]} />
    </section>
    <section><Choice answer="start" legend={t.start} options={[
      { kind: 'dry', label: t.dry, fields: [] },
      { kind: 'water', label: t.wet, fields: [{ name: 'level_m', label: of => of.draft.water.level, hint: t.levelHint }] },
    ]} /></section>
  </>
}

function Friction() {
  const t = texts().draft.friction
  return <Choice answer="friction" legend={t.title} options={[
    { kind: 'roughness', label: t.roughness, fields: [{ name: 'manning_n', label: of => of.draft.friction.n, hint: t.nHint }, { name: 'source', label: of => of.draft.friction.source, text: true }] },
    { kind: 'no_friction', label: t.none, note: t.noneNote, fields: [] },
  ]} />
}

function Places() {
  const { session, view, entries, aim, setAim } = useDraft()
  const t = texts().draft.question
  const places = view?.answers.places
  const lost = view ? outside(view) : []
  // A click on the map fills the position, and the boxes can still correct it.
  const typed = { ...entries.places?.typed }
  const open = aim?.answer === 'places' || Object.keys(typed).length > 0
  const change = (name: string) => (value: string) => session.enter('places', { typed: { ...typed, [name]: value } })
  const remove = (removed: typeof lost) => void session.change('places', saved => without(saved.places, removed))
  async function add(event: FormEvent) {
    event.preventDefault()
    const [name = '', easting_m, northing_m] = [typed.name?.trim(), readValue(typed.easting ?? '').value, readValue(typed.northing ?? '').value]
    const wrong = !name ? message(({ draft }) => draft.refused.incomplete(draft.question.name))
      : easting_m == null || northing_m == null ? message(({ draft }) => draft.question.where) : undefined
    session.enter('places', { typed, wrong })
    if (wrong) return void session.commit('places')
    if (await session.change('places', saved => [...saved.places ?? [], { name, easting_m, northing_m }], session.entries.places)) setAim(null)
  }
  return <div className="draft-answer"><h3>{t.places}</h3>
    {!places && <small>{t.placesHint}</small>}
    {places?.length === 0 && <p className="draft-fact">{t.noneSaved}</p>}
    <ul className="draft-places">{places?.map(place => <li key={place.name}><strong>{place.name}</strong>
      <button type="button" className="button" aria-label={`${t.remove} ${place.name}`}
        onClick={() => remove([place])}>{t.remove}</button></li>)}</ul>
    {lost.length > 0 && <button type="button" className="button" onClick={() => remove(lost)}>{t.removeOutside(lost.map(({ name }) => name).join(', '))}</button>}
    {open ? <form className="draft-boxes" onSubmit={event => void add(event)}>
      <small>{t.where}</small>
      <Box text label={t.name} value={typed.name ?? ''} change={change('name')} />
      <div className="draft-value"><Box label={t.easting} value={typed.easting ?? ''} change={change('easting')} />
        <Box label={t.northing} value={typed.northing ?? ''} change={change('northing')} /></div>
      <div className="draft-actions"><button type="submit" className="button primary">{t.save}</button>
        <button type="button" className="button" onClick={() => { session.discard('places'); setAim(null) }}>{texts().draft.map.cancel}</button></div>
    </form> : <div className="draft-actions">
      <button type="button" className="button" id="answer-places" disabled={!view?.ground} onClick={() => setAim({ answer: 'places' })}>{t.add}</button>
      {!places && <button type="button" className="button" onClick={() => void session.change('places', saved => saved.places ?? [])}>{t.none}</button>}
    </div>}
    <Problem answer="places" />
  </div>
}

function Question() {
  const t = texts().draft.question
  const flood = useDraft().view?.answers.discharge_m3_s
  const last = typeof flood === 'object' ? flood.series.at(-1)![0]! : 0
  return <>
    <Value answer="duration_s" label={t.duration} hint={last ? t.covers(wholeDuration(last)) : undefined} units={[{ label: t.min, size: 60 }, { label: t.h, size: 3600 }, { label: t.s, size: 1 }]} />
    <Value answer="depth_threshold_m" label={t.threshold} />
    <Places />
  </>
}

export const stepPanels: Record<Exclude<StepName, 'run'>, () => React.ReactNode> = { ground: Ground, water: Water, friction: Friction, question: Question }
