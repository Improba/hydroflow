import { useState } from 'react'
import { currentLanguage, exact, t as texts, wholeDuration } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import { otherUnit, pasted, readCurve, readTable, shownTable, typedCurve, typedTable } from './curve.ts'
import type { Saved } from './curve.ts'
import { curveText } from './draft.ts'
import type { DraftView, Entry } from './draft.ts'
import { Box, Problem, useDraft } from './fields.tsx'

const [wide, high, top] = [300, 84, 14]

/** The saved series, drawn to be recognised. Its sentence gives the numbers. */
function Preview({ points, facts, end }: { points: number[][]; facts: DraftView['curves'][number]; end?: number }) {
  const river = facts.answer === 'discharge_m3_s'
  const [last, values] = [points.at(-1)![0]!, points.map(point => point[1]!)]
  const floor = river ? 0 : Math.min(...values)
  const range = Math.max(...values) - floor || 1
  const x = (seconds: number) => 4 + (wide - 8) * seconds / (last || 1)
  const y = (value: number) => high - (high - top) * (value - floor) / range
  const said = curveText(facts)
  return <figure className="draft-curve">
    <svg viewBox={`0 0 ${wide} ${high + 16}`} role="img" aria-label={said}>
      <path className="draft-curve-axis" d={`M4 ${high}H${wide - 4}`} />
      {end !== undefined && end < last && <path className="draft-curve-end" d={`M${x(end)} ${top}V${high}`} />}
      <polyline points={points.map(([seconds, value]) => `${x(seconds!)},${y(value!)}`).join(' ')} />
      <circle cx={x(facts.highest_time_s)} cy={y(facts.highest)} r="3.5" />
      <text x="4" y={high + 13}>0 h</text><text x={wide - 4} y={high + 13} textAnchor="end">{wholeDuration(last)}</text>
    </svg>
    <figcaption role="status">{said.charAt(0).toUpperCase() + said.slice(1)}.</figcaption>
  </figure>
}

/** A table as the person sees it. It is kept with the numbers as read in the language of the moment. */
function Table({ value, change, ...box }: { value: string; change: (text: string) => void; onBlur: () => void; 'aria-describedby': string }) {
  const [raw, setRaw] = useState({ value: '', text: '', language: '' })
  const shown = raw.value === value && raw.language === currentLanguage() ? raw.text : shownTable(value)
  return <textarea {...box} rows={6} spellCheck={false} value={shown} placeholder={texts().draft.curve.example}
    onChange={event => {
      const { value: all, selectionEnd } = event.currentTarget
      const text = (event.nativeEvent as InputEvent).inputType === 'insertFromPaste' ? pasted(all) : all
      const next = typedTable(text, value, shown, selectionEnd)
      setRaw({ value: next, text, language: currentLanguage() })
      change(next)
    }} />
}

/** A value that holds, or a series pasted from a spreadsheet. `wrap` makes the answer that holds it. */
export function CurveInput({ answer, saved, label, hint, steady, varies, wrap = entry => entry }: {
  answer: 'discharge_m3_s' | 'outflow'; saved?: Saved; label: (texts: Texts) => string; hint: string; steady: string; varies: string; wrap?: (entry: Entry) => Entry
}) {
  const { session, view } = useDraft()
  const t = texts().draft.curve
  const pending = session.entries[answer]
  const written = session.typed(answer)?.typed
  const typed = written?.mode ? written : typedCurve(saved)
  const river = answer === 'discharge_m3_s'
  const facts = view?.curves.find(curve => curve.answer === answer)
  const enter = (change: Record<string, string>) => session.enter(answer, wrap(readCurve({ ...typed, ...change }, label, river ? 0 : undefined)))
  const commit = () => void session.commit(answer)
  const unit = typed.unit ?? '3600'
  const titles = typed.mode === 'series' && readTable(typed.text ?? '', Number(unit)).titles
  async function open(file?: File) {
    if (!file) return
    const bytes = await file.arrayBuffer()
    let text: string
    // Spreadsheets in French often save in the older encoding.
    try { text = new TextDecoder('utf-8', { fatal: true }).decode(bytes) } catch { text = new TextDecoder('windows-1252').decode(bytes) }
    enter({ text: typedTable(pasted(text)) })
    commit()
  }
  return <div className="draft-choice">
    {(['constant', 'series'] as const).map((mode, index) => <div key={mode}>
      <label className="draft-option"><input type="radio" name={`curve-${answer}`} id={index || !river ? undefined : `answer-${answer}`}
        checked={typed.mode === mode} onChange={() => { enter({ mode }); commit() }} /> {index ? varies : steady}</label>
      {typed.mode === mode && <div className="draft-boxes">{mode === 'constant'
        ? <Box label={label(texts())} hint={hint} value={typed.value ?? ''} problem={`problem-${answer}`} commit={commit}
          change={value => river && typeof saved !== 'object' && !value.trim() ? session.enter(answer, { typed: { ...typed, value }, value: null }) : enter({ value })} />
        : <>
          <label className="editor-field"><span>{t.unit}</span><select value={unit} onChange={event => { enter({ unit: event.currentTarget.value }); commit() }}>
            <option value="3600">{texts().draft.question.h}</option><option value="60">{texts().draft.question.min}</option>
            <option value="1">{texts().draft.question.s}</option></select></label>
          <label className="editor-field"><span>{t.paste(label(texts()))}</span>
            <Table value={typed.text ?? ''} aria-describedby={`problem-${answer}`} change={text => enter({ text })} onBlur={commit} /><small>{t.pasteHint} {hint}</small></label>
          {titles && <small>{t.titles(titles)}</small>}
          {titles && otherUnit(titles, Number(unit)) && <p className="draft-caution" role="alert">{t.otherUnit}</p>}
          <Problem answer={answer} />
          {!pending && facts && typeof saved === 'object' && <Preview points={saved.series} facts={facts} end={view?.answers.duration_s} />}
          <label className="editor-field"><span>{t.file}</span><input type="file" accept=".csv,.txt,text/csv,text/plain"
            onChange={event => { void open(event.currentTarget.files?.[0]); event.currentTarget.value = '' }} /></label>
        </>}</div>}
    </div>)}
    {typed.mode === 'constant' && typed.text && <small>{t.replaced}</small>}
    {typed.mode !== 'series' && <Problem answer={answer} />}
    {!river && view?.ground?.outlet_bed_m != null && <small>{t.bed(exact(Number(view.ground.outlet_bed_m.toFixed(2))))}</small>}
  </div>
}
