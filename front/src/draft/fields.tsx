import { createContext, useContext } from 'react'
import type { ComponentProps, ReactNode } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import { exact, plain, t as texts } from '../lang/index.ts'
import { NumberInput } from '../studio/ui.tsx'
import { exactDuration, readChoice, readValue, showValue, timeUnit, tooLarge } from './draft.ts'
import type { AnswerName, DraftSession, DraftView, Option, Pending } from './draft.ts'

/** What the next click on the map gives. */
export type Aim = { answer: 'terrain' | 'river' | 'outlet' | 'places'; first?: MapCell; far?: boolean }

export type Draft = {
  session: DraftSession
  view: DraftView | null
  entries: Partial<Record<AnswerName, Pending>>
  aim: Aim | null
  setAim: (aim: Aim | null) => void
}

export const DraftContext = createContext<Draft | null>(null)
export function useDraft() {
  return useContext(DraftContext)!
}

/** Why an answer is not saved and what to do, or what the server asks to correct in a saved one. */
export function Problem({ answer }: { answer: AnswerName }) {
  const { session, view, entries } = useDraft()
  const t = texts().draft.refused
  const entry = entries[answer]
  // A large ground is not a mistake: its step asks for the size of the cells.
  const wrong = !(answer === 'terrain' && view && tooLarge(view)) && view?.answers[answer] !== undefined && view.missing.find(item => item.answer === answer)?.message
  const message = entry ? entry.state === 'stopped' && entry.message : wrong
  const saved = view?.answers[answer]
  return message ? <div className="editor-error" role="alert" id={`problem-${answer}`}>{plain(message)}
    {entry?.conflict && typeof saved !== 'object' && ` ${t.now(answer === 'duration_s' && saved ? exactDuration(Number(saved)) : typeof saved === 'number' ? exact(saved) : saved)}`}
    {/* The box keeps the focus, or leaving it would save again and take the button away. */}
    {entry && <div className="draft-actions" onMouseDown={event => event.preventDefault()}>
      {entry.value !== undefined && <button type="button" className="button" onClick={() => void session.keep(answer)}>{entry.conflict ? t.keep : t.retry}</button>}
      <button type="button" className="button" onClick={() => session.discard(answer)}>{t.drop}</button></div>}
  </div> : null
}

type BoxProps = { label: string; hint?: string; text?: boolean; value: string; id?: string; problem?: string; change: (value: string) => void; commit?: () => void }

/** A box saved after a pause, or when the person leaves it or presses Enter. */
export function Box({ label, hint, text = false, value, id, problem, change, commit }: BoxProps) {
  const box: ComponentProps<'input'> = { id, 'aria-describedby': problem, onBlur: () => commit?.(),
    onKeyDown: event => { if (commit && event.key === 'Enter') event.currentTarget.blur() } }
  return <label className="editor-field"><span>{label}</span>
    {text ? <input {...box} value={value} autoComplete="off" maxLength={160} onChange={event => change(event.currentTarget.value)} />
      : <NumberInput {...box} value={value} maxLength={40} change={change} />}
    {hint && <small>{hint}</small>}
  </label>
}

/** An answer in one box. The unit typed stays. A saved duration comes back in the largest unit that gives it exactly. */
export function Value({ answer, label, hint, text, units }: {
  answer: AnswerName; label: string; hint?: string; text?: boolean; units?: { label: string; size: number }[]
}) {
  const { session, view } = useDraft()
  const entry = session.typed(answer)
  const saved = view?.answers[answer] as string | number | undefined
  const unit = units && Number(entry?.typed.unit ?? (saved ? timeUnit(Number(saved)) : units[0]!.size))
  const value = entry?.typed.value ?? showValue(saved, unit)
  return <div className="draft-answer">
    <div className="draft-value">
      <Box id={`answer-${answer}`} {...{ label, hint, text, value }} problem={`problem-${answer}`}
        change={next => session.enter(answer, readValue(next, text, unit))} commit={() => void session.commit(answer)} />
      {units && <label className="editor-field"><span>{texts().draft.question.unit}</span>
        <select value={unit} onChange={event => {
          session.enter(answer, readValue(value, text, Number(event.currentTarget.value)))
          void session.commit(answer)
        }}>{units.map(({ label, size }) => <option key={size} value={size}>{label}</option>)}</select>
      </label>}
    </div>
    <Problem answer={answer} />
  </div>
}

/** An answer chosen among a few, with the boxes of the one chosen. With a hint, its parent shows the problem. */
export function Choice({ answer, legend, tag = 'kind', options, hint }: {
  answer: AnswerName; legend: string; tag?: string; options: (Option & { body?: ReactNode })[]; hint?: (kind: string) => string
}) {
  const { session, view } = useDraft()
  const saved = view?.answers[answer] as Record<string, string | number> | undefined
  const entry = session.typed(answer)
  const kind = entry?.kind ?? saved?.[tag]
  const typed = entry?.typed ?? Object.fromEntries(Object.entries(saved ?? {}).map(([name, value]) => [name, showValue(value)]))
  return <fieldset className="draft-answer draft-choice">
    <legend>{legend}</legend>
    {options.map((option, index) => <div key={option.kind}>
      <label className={option.note ? 'draft-option draft-quiet' : 'draft-option'}><input type="radio" name={`choice-${answer}`} id={index || hint ? undefined : `answer-${answer}`}
        checked={kind === option.kind} onChange={() => {
          session.enter(answer, option.read ? option.read(typed) : readChoice(tag, option, typed))
          void session.commit(answer)
        }} /> {option.label}{option.note && `. ${option.note}`}</label>
      {kind === option.kind && option.body && <div className="draft-boxes">{option.body}</div>}
      {kind === option.kind && option.fields.length > 0 && <div className="draft-boxes">
        {hint && <small>{hint(option.kind)}</small>}
        {option.fields.map(field => <Box key={field.name} label={field.label(texts())} hint={field.hint} text={field.text}
          value={typed[field.name] ?? ''} problem={`problem-${answer}`} commit={() => void session.commit(answer)}
          change={value => session.enter(answer, readChoice(tag, option, { ...typed, [field.name]: value }))} />)}
      </div>}
    </div>)}
    {!hint && !options.find(option => option.kind === kind)?.body && <Problem answer={answer} />}
  </fieldset>
}
