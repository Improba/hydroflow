import { useState } from 'react'
import { message, say, t } from '../lang/index.ts'
import { errorMessage, json } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { NumberInput } from '../studio/ui.tsx'
import { fieldNames, fromSettings, toSettings } from './settings.ts'
import type { Settings } from './settings.ts'

interface Props {
  study: Study
  locked: boolean
  change: (next: Study) => void
  onPendingChange: (pending: boolean) => void
}

export function SettingsEditor({ study, locked, change, onPendingChange }: Props) {
  const s = t().prepare.settings
  // Only what was typed is kept. The other boxes follow the study and the language.
  const [typed, setTyped] = useState<Partial<Settings>>({})
  const [pending, setPending] = useState(false)
  const [issue, setIssue] = useState('')
  const [raw, setRaw] = useState<string | null>(null)
  const [checking, setChecking] = useState(false)
  const initial = toSettings(study)
  const values = { ...initial, ...typed }
  const advanced = ['limit', 'gravity', 'cfl', 'dry'] as const
  const changed = advanced.filter(key => initial[key] !== values[key]).length
  function edit(next: Partial<Settings>, text: string | null = null) {
    const dirty = text !== null || JSON.stringify(initial) !== JSON.stringify({ ...initial, ...next })
    setTyped(next)
    setPending(dirty)
    onPendingChange(dirty)
    setRaw(text)
    setIssue('')
  }
  function field(key: Exclude<keyof Settings, 'saved'>, type: 'text' | 'decimal' = 'decimal') {
    const label = s.labels[key]
    const box = { 'aria-label': label, 'data-default': initial[key] || s.noLimit, 'data-rationale': s.reasons[key], value: values[key] }
    const change = (value: string) => edit({ ...typed, [key]: value })
    return <label className="editor-field">
      <span>{label}</span>
      {type === 'text' ? <input autoComplete="off" {...box} onChange={event => change(event.target.value)} /> : <NumberInput {...box} change={change} />}
      <small><b>{initial[key] === values[key] ? s.prefilled : s.edited}</b> · {s.reasons[key]}</small>
    </label>
  }
  async function apply() {
    try {
      let next: Study
      if (raw !== null) {
        setChecking(true)
        await json('/api/v1/studio/validate', undefined, raw)
        next = JSON.parse(raw) as Study
        if (next.model !== 'swe_2d') throw new Error(message(texts => texts.prepare.settings.errors.keepHydraulic))
      } else {
        next = fromSettings(study, values)
      }
      change(next)
      setTyped({})
      setIssue('')
      setRaw(null)
      setPending(false)
      onPendingChange(false)
    } catch (error) {
      setIssue(errorMessage(error))
    } finally {
      setChecking(false)
    }
  }
  return <>
    <p className="editor-note">{s.intro}</p>
    <fieldset className="settings-fields" disabled={locked || checking}>
      {raw === null ? <>
        {field('name', 'text')}
        {field('start', 'text')}
        {field('duration')}
        {field('interval')}
        {field('threads')}
        <fieldset className="editor-group"><legend>{s.saved}</legend>
          {fieldNames.map(key => <label className="output-choice" key={key}>
            <input type="checkbox" checked={values.saved.includes(key)} data-default={String(initial.saved.includes(key))}
              data-rationale={s.reasons[key]} onChange={e => edit({ ...typed, saved: e.target.checked
                ? [...values.saved, key] : values.saved.filter(value => value !== key) })} />
            <span>{s.fields[key]}<small><b>{initial.saved.includes(key) === values.saved.includes(key) ? s.prefilled : s.edited}</b> · {s.reasons[key]}</small></span>
          </label>)}
        </fieldset>
        <details className="advanced-settings">
          <summary>{s.advanced(advanced.length, changed)}</summary>
          {field('limit')}
          {field('gravity')}
          {field('cfl')}
          {field('dry')}
          <button type="button" className="button" disabled={pending}
            onClick={() => edit(typed, JSON.stringify(study, null, 2))}>{s.editJson}</button>
        </details>
      </> : <label className="editor-field">{s.json}
        <textarea aria-label={s.json} rows={18} spellCheck={false} value={raw}
          data-default={s.active} data-rationale={s.jsonReason}
          onChange={event => edit(typed, event.target.value)} />
        <small><b>{raw === JSON.stringify(study, null, 2) ? s.prefilled : s.edited}</b> · {s.jsonReason} {s.jsonCheck}</small>
      </label>}
    </fieldset>
    {issue && <p role="alert" className="editor-error">{say(issue)}</p>}
    <div className="settings-actions">
      <button className="button primary" disabled={!pending || locked || checking} onClick={() => void apply()}>
        {checking ? s.checking : s.apply}
      </button>
      <button className="button" disabled={!pending || locked || checking} onClick={() => edit({})}>{s.discard}</button>
    </div>
  </>
}
