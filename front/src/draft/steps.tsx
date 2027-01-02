import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { inspectTerrain } from '../prepare/terrain-api.ts'
import { errorMessage } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { groundSize, outside, plain, readValue } from './draft.ts'
import type { StepName } from './draft.ts'
import { Box, Choice, Problem, useDraft, Value } from './fields.tsx'
import { texts } from './texts.ts'

function GroundFile({ done }: { done: () => void }) {
  const { session, view } = useDraft()
  const t = texts.ground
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
      session.enter('terrain', { typed: {}, value: { artefact_sha256 } })
      if (await session.commit('terrain')) done()
    } catch (error) {
      const message = errorMessage(error)
      if (/missing a vertical/u.test(message)) setVertical(true)
      else setProblem(plain(message))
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
      {problem && <p className="editor-error" role="alert">{problem}</p>}
      <div className="draft-actions"><button type="submit" className="button primary" disabled={busy}>{busy ? t.reading : t.use}</button></div>
    </>}
    {view?.answers.terrain && <button type="button" className="button" onClick={done}>{t.keep}</button>}
    <Problem answer="terrain" />
  </form>
}

function Ground() {
  const { view } = useDraft()
  const [replacing, setReplacing] = useState(false)
  const t = texts.ground
  const ground = view?.ground
  if (!ground || replacing) return <GroundFile done={() => setReplacing(false)} />
  const heights = [ground.lowest_m, ground.highest_m].map(height => number(Number((height ?? 0).toFixed(1)))) as [string, string]
  return <>
    <div className="draft-answer"><p className="draft-fact">{t.facts(...groundSize(ground), ...heights)}</p>
      <button type="button" className="button" id="answer-terrain" onClick={() => setReplacing(true)}>{t.replace}</button>
      <Problem answer="terrain" /></div>
    <Choice answer="bed" legend={t.bed} options={[
      { kind: 'bathymetry', label: t.yes, fields: [{ name: 'source', label: t.bedSource, text: true }] },
      { kind: 'assumption', label: t.no, fields: [{ name: 'description', label: t.bedAssumption, hint: t.bedAssumptionHint, text: true }] },
    ]} />
  </>
}

function Opening({ answer }: { answer: 'river' | 'outlet' }) {
  const { view, aim, setAim } = useDraft()
  const t = texts.water
  const reach = view?.answers[answer]
  const open = view?.openings.find(item => item.answer === answer)
  const ground = view?.ground
  const ends = (edge: string) => {
    const [low, high] = edge === 'north' || edge === 'south' ? ['min_easting_m', 'max_easting_m'] as const : ['min_northing_m', 'max_northing_m'] as const
    return ground ? t.range(ground.extent[low], ground.extent[high]) : ''
  }
  const fields = [{ name: 'from_m', label: t.from }, { name: 'to_m', label: t.to }]
  return <div className="draft-answer">
    {reach && open && <p className="draft-fact" role="status">{t.opening(number(Math.abs(reach.to_m - reach.from_m)), number(open.width_m), number(ground!.cell_size_m), open.edge)}</p>}
    <button type="button" id={`answer-${answer}`} className={reach ? 'button' : 'button primary'} disabled={!ground || aim?.answer === answer}
      onClick={() => setAim({ answer })}>{reach ? t.again : t.show}</button>
    <Problem answer={answer} />
    <details className="draft-more"><summary>{t.typed}</summary>
      <Choice answer={answer} legend={t.edge} tag="edge" hint={ends}
        options={(['north', 'east', 'south', 'west'] as const).map(edge => ({ kind: edge, label: edge.charAt(0).toUpperCase() + edge.slice(1), fields }))} />
    </details>
  </div>
}

function Water() {
  const t = texts.water
  return <>
    <section><h3>{t.river}</h3>
      <Opening answer="river" />
      <Value answer="discharge_m3_s" label={t.discharge} hint={t.dischargeHint} />
      <details className="draft-more"><summary>{t.slopeBefore}</summary>
        <Value answer="river_slope" label={t.slopeBeforeField} hint={t.slopeBeforeHint} /></details>
    </section>
    <section><h3>{t.outlet}</h3>
      <Opening answer="outlet" />
      <Choice answer="outflow" legend={t.after} options={[
        { kind: 'slope', label: t.goesOn, fields: [{ name: 'slope', label: t.slope, hint: t.slopeHint }] },
        { kind: 'free', label: t.free, fields: [] },
      ]} />
    </section>
    <section><Choice answer="start" legend={t.start} options={[
      { kind: 'dry', label: t.dry, fields: [] },
      { kind: 'water', label: t.wet, fields: [{ name: 'level_m', label: t.level, hint: t.levelHint }] },
    ]} /></section>
  </>
}

function Friction() {
  const t = texts.friction
  return <Choice answer="friction" legend={t.title} options={[
    { kind: 'roughness', label: t.roughness, fields: [{ name: 'manning_n', label: t.n, hint: t.nHint }, { name: 'source', label: t.source, text: true }] },
    { kind: 'no_friction', label: t.none, note: t.noneNote, fields: [] },
  ]} />
}

function Places() {
  const { session, view, entries, aim, setAim } = useDraft()
  const t = texts.question
  const places = view?.answers.places
  const lost = view ? outside(view) : []
  // A click on the map fills the position, and the boxes can still correct it.
  const typed = { ...entries.places?.typed }
  const open = aim?.answer === 'places' || Object.keys(typed).length > 0
  const change = (name: string) => (value: string) => session.enter('places', { typed: { ...typed, [name]: value } })
  const remove = (names: string[]) => void session.change('places', saved => (saved.places ?? []).filter(({ name }) => !names.includes(name)))
  async function add(event: FormEvent) {
    event.preventDefault()
    const [name = '', easting_m, northing_m] = [typed.name?.trim(), readValue(typed.easting ?? '').value, readValue(typed.northing ?? '').value]
    const wrong = !name ? texts.refused.incomplete(t.name) : easting_m == null || northing_m == null ? t.where : undefined
    session.enter('places', { typed, wrong })
    if (wrong) return void session.commit('places')
    if (await session.change('places', saved => [...saved.places ?? [], { name, easting_m, northing_m }], session.entries.places)) setAim(null)
  }
  return <div className="draft-answer"><h3>{t.places}</h3>
    {!places && <small>{t.placesHint}</small>}
    {places?.length === 0 && <p className="draft-fact">{t.noneSaved}</p>}
    <ul className="draft-places">{places?.map(place => <li key={place.name}><strong>{place.name}</strong>
      <button type="button" className="button" aria-label={`${t.remove} ${place.name}`}
        onClick={() => remove([place.name])}>{t.remove}</button></li>)}</ul>
    {lost.length > 0 && <button type="button" className="button" onClick={() => remove(lost)}>{t.removeOutside(lost.join(', '))}</button>}
    {open ? <form className="draft-boxes" onSubmit={event => void add(event)}>
      <small>{t.where}</small>
      <Box text label={t.name} value={typed.name ?? ''} change={change('name')} />
      <div className="draft-value"><Box label={t.easting} value={typed.easting ?? ''} change={change('easting')} />
        <Box label={t.northing} value={typed.northing ?? ''} change={change('northing')} /></div>
      <div className="draft-actions"><button type="submit" className="button primary">{t.save}</button>
        <button type="button" className="button" onClick={() => { session.discard('places'); setAim(null) }}>{texts.map.cancel}</button></div>
    </form> : <div className="draft-actions">
      <button type="button" className="button" id="answer-places" disabled={!view?.ground} onClick={() => setAim({ answer: 'places' })}>{t.add}</button>
      {!places && <button type="button" className="button" onClick={() => void session.change('places', saved => saved.places ?? [])}>{t.none}</button>}
    </div>}
    <Problem answer="places" />
  </div>
}

function Question() {
  const t = texts.question
  return <>
    <Value answer="duration_s" label={t.duration} units={[{ label: t.min, size: 60 }, { label: t.h, size: 3600 }]} />
    <Value answer="depth_threshold_m" label={t.threshold} />
    <Places />
  </>
}

export const stepPanels: Record<Exclude<StepName, 'run'>, () => React.ReactNode> = { ground: Ground, water: Water, friction: Friction, question: Question }
