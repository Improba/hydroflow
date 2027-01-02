import { createContext, useContext, useState } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import { readDecimal } from '../studio/grid.ts'
import { readChoice } from './draft.ts'
import type { AnswerName, DraftSession, DraftView, Option } from './draft.ts'
import { texts } from './texts.ts'

/** What a person typed that is not saved, with the reason when it was refused. */
export type Entry = { kind?: string; typed: Record<string, string>; message?: string }
/** What the next click on the map gives. */
export type Aim = { answer: 'river' | 'outlet' | 'places'; first?: MapCell; note?: string }

export type Draft = {
  session: DraftSession
  view: DraftView | null
  entries: Partial<Record<AnswerName, Entry>>
  enter: (answer: AnswerName, entry?: Entry) => void
  /** Undefined removes the answer. An entry is kept until its answer is saved. */
  save: (answer: AnswerName, value: unknown, entry?: Entry) => Promise<boolean>
  reread: () => Promise<void>
  aim: Aim | null
  setAim: (aim: Aim | null) => void
}

export const DraftContext = createContext<Draft | null>(null)
export function useDraft() {
  return useContext(DraftContext)!
}

/** The reason of a refusal, or what the server asks to correct in a saved answer. */
export function Problem({ answer }: { answer: AnswerName }) {
  const { view, entries } = useDraft()
  const wrong = view?.answers[answer] !== undefined && view.missing.find(item => item.answer === answer)?.message
  const message = entries[answer]?.message ?? wrong
  return message ? <p className="editor-error" role="alert" id={`problem-${answer}`}>{message}</p> : null
}

type BoxProps = { label: string; hint?: string; text?: boolean; value: string; id?: string; problem?: string; change: (value: string) => void; commit?: () => void }

/** A box saved when the person leaves it or presses Enter. */
export function Box({ label, hint, text = false, value, id, problem, change, commit }: BoxProps) {
  return <label className="editor-field"><span>{label}</span>
    <input id={id} value={value} inputMode={text ? undefined : 'decimal'} autoComplete="off" maxLength={text ? 160 : 40}
      aria-describedby={problem} onChange={event => change(event.currentTarget.value)} onBlur={commit}
      onKeyDown={event => { if (commit && event.key === 'Enter') event.currentTarget.blur() }} />
    {hint && <small>{hint}</small>}
  </label>
}

/** An answer in one box. A unit multiplies what is typed, and the answer is then a whole number. */
export function Value({ answer, label, hint, text, units }: {
  answer: AnswerName; label: string; hint?: string; text?: boolean; units?: { label: string; size: number }[]
}) {
  const { view, entries, enter, save } = useDraft()
  const saved = view?.answers[answer] as string | number | undefined
  const [chosen, choose] = useState<number>()
  const unit = chosen ?? units?.findLast(({ size }) => Number(saved) % size === 0)?.size ?? units?.[0]?.size ?? 1
  const shown = saved === undefined ? '' : typeof saved === 'string' ? saved : String(Number((saved / unit).toPrecision(6)))
  const entry = entries[answer]
  const value = entry?.typed.value ?? shown
  function commit(size = unit) {
    if (value.trim() === shown && size === unit) return enter(answer)
    if (!value.trim()) return void save(answer, undefined, { typed: {} })
    const typed = text ? value.trim() : readDecimal(value)
    if (Number.isNaN(typed)) return enter(answer, { typed: { value }, message: texts.refused.number })
    void save(answer, units ? Math.round(Number(typed) * size) : typed, { typed: { value } })
  }
  return <div className="draft-answer">
    <div className="draft-value">
      <Box id={`answer-${answer}`} {...{ label, hint, text, value }} problem={`problem-${answer}`}
        change={next => enter(answer, { typed: { value: next } })} commit={() => commit()} />
      {units && <label className="editor-field"><span>{texts.question.unit}</span>
        <select value={unit} onChange={event => {
          const size = Number(event.currentTarget.value)
          choose(size)
          commit(size)
        }}>{units.map(({ label, size }) => <option key={size} value={size}>{label}</option>)}</select>
      </label>}
    </div>
    <Problem answer={answer} />
  </div>
}

/** An answer chosen among a few, with the boxes of the one chosen. With a hint, its parent shows the problem. */
export function Choice({ answer, legend, tag = 'kind', options, hint }: {
  answer: AnswerName; legend: string; tag?: string; options: Option[]; hint?: (kind: string) => string
}) {
  const { view, entries, enter, save } = useDraft()
  const saved = view?.answers[answer] as Record<string, string | number> | undefined
  const entry = entries[answer]
  const kind = entry?.kind ?? saved?.[tag]
  const typed: Record<string, string> = entry?.typed ?? Object.fromEntries(Object.entries(saved ?? {}).map(([name, value]) => [name, String(value)]))
  function choose(option: Option) {
    const next = { kind: option.kind, typed }
    if (!option.fields.length) return void save(answer, { [tag]: option.kind }, next)
    enter(answer, next)
    // The earlier answer no longer holds, so it must not run by mistake.
    if (saved) void save(answer, undefined)
  }
  function commit(option: Option) {
    if (!entry) return
    const value = readChoice(tag, option, typed)
    if (value && typeof value === 'object') return void save(answer, value, entry)
    const begun = option.fields.length > 1 && option.fields.some(({ name }) => typed[name]?.trim())
    enter(answer, { ...entry, message: value ?? (begun ? texts.refused.incomplete : undefined) })
    if (saved) void save(answer, undefined)
  }
  return <fieldset className="draft-answer draft-choice">
    <legend>{legend}</legend>
    {options.map((option, index) => <div key={option.kind}>
      <label className="draft-option"><input type="radio" name={`choice-${answer}`} id={index || hint ? undefined : `answer-${answer}`}
        checked={kind === option.kind} onChange={() => choose(option)} /> {option.label}</label>
      {kind === option.kind && option.fields.length > 0 && <div className="draft-boxes">
        {hint && <small>{hint(option.kind)}</small>}
        {option.fields.map(field => <Box key={field.name} label={field.label} hint={field.hint} text={field.text}
          value={typed[field.name] ?? ''} problem={`problem-${answer}`} commit={() => commit(option)}
          change={value => enter(answer, { kind: option.kind, typed: { ...typed, [field.name]: value } })} />)}
      </div>}
    </div>)}
    {!hint && <Problem answer={answer} />}
  </fieldset>
}
