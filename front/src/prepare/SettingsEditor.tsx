import { useState } from 'react'
import { errorMessage, json } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { fieldNames, fields, fromSettings, reasons, toSettings } from './settings.ts'
import type { Settings } from './settings.ts'

interface Props {
  study: Study
  locked: boolean
  change: (next: Study) => void
  onPendingChange: (pending: boolean) => void
}

export function SettingsEditor({ study, locked, change, onPendingChange }: Props) {
  const [values, setValues] = useState(() => toSettings(study))
  const [pending, setPending] = useState(false)
  const [issue, setIssue] = useState('')
  const [raw, setRaw] = useState<string | null>(null)
  const [checking, setChecking] = useState(false)
  const initial = toSettings(study)
  const advanced = ['limit', 'gravity', 'cfl', 'dry'] as const
  const changed = advanced.filter(key => initial[key] !== values[key]).length
  function edit(next: Settings, text: string | null = null) {
    const dirty = text !== null || JSON.stringify(initial) !== JSON.stringify(next)
    setValues(next)
    setPending(dirty)
    onPendingChange(dirty)
    setRaw(text)
    setIssue('')
  }
  function field(key: Exclude<keyof Settings, 'saved'>, label: string, type = 'number') {
    return <label className="editor-field">
      <span>{label}</span>
      <input type={type} aria-label={label} step={type === 'number' ? 'any' : undefined}
        data-default={initial[key] || "No integration deadline"} data-rationale={reasons[key]} value={values[key]}
        onChange={event => edit({ ...values, [key]: event.target.value })} />
      <small><b>{initial[key] === values[key] ? 'Prefilled' : 'Edited'}</b> · {reasons[key]}</small>
    </label>
  }
  async function apply() {
    try {
      let next: Study
      if (raw !== null) {
        setChecking(true)
        await json('/api/v1/studio/validate', undefined, raw)
        next = JSON.parse(raw) as Study
        if (next.model !== 'swe_2d') throw new Error('Keep a hydraulic study in this workspace.')
      } else {
        next = fromSettings(study, values)
      }
      change(next)
      setValues(toSettings(next))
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
    <p className="editor-note">Prefilled from this study. Review the values and the reason for each before running.</p>
    <fieldset className="settings-fields" disabled={locked || checking}>
      {raw === null ? <>
        {field('name', 'Study name', 'text')}
        {field('start', 'Start time (UTC)', 'text')}
        {field('duration', 'Duration (s)')}
        {field('interval', 'Save every (s)')}
        {field('threads', 'Worker threads')}
        <fieldset className="editor-group"><legend>Saved fields</legend>
          {fieldNames.map(key => <label className="output-choice" key={key}>
            <input type="checkbox" checked={values.saved.includes(key)} data-default={String(initial.saved.includes(key))}
              data-rationale={reasons[key]} onChange={e => edit({ ...values, saved: e.target.checked
                ? [...values.saved, key] : values.saved.filter(value => value !== key) })} />
            <span>{fields[key]}<small><b>{initial.saved.includes(key) === values.saved.includes(key) ? 'Prefilled' : 'Edited'}</b> · {reasons[key]}</small></span>
          </label>)}
        </fieldset>
        <details className="advanced-settings">
          <summary>Advanced settings · {advanced.length} total · {changed} changed</summary>
          {field('limit', 'Integration time limit (ms)')}
          {field('gravity', 'Gravity (m/s²)')}
          {field('cfl', 'Courant number')}
          {field('dry', 'Dry depth (m)')}
          <button type="button" className="button" disabled={pending}
            onClick={() => edit(values, JSON.stringify(study, null, 2))}>Edit full study JSON</button>
        </details>
      </> : <label className="editor-field">Study JSON
        <textarea aria-label="Study JSON" rows={18} spellCheck={false} value={raw}
          data-default="Active study" data-rationale="Starts with the complete active study including geometry and source records."
          onChange={event => edit(values, event.target.value)} />
        <small><b>{raw === JSON.stringify(study, null, 2) ? 'Prefilled' : 'Edited'}</b> · Starts with the complete active study including geometry and source records. Applying checks the entire file.</small>
      </label>}
    </fieldset>
    {issue && <p role="alert" className="editor-error">{issue}</p>}
    <div className="settings-actions">
      <button className="button primary" disabled={!pending || locked || checking} onClick={() => void apply()}>
        {checking ? 'Checking…' : 'Apply settings'}
      </button>
      <button className="button" disabled={!pending || locked || checking} onClick={() => edit(initial)}>Discard edits</button>
    </div>
  </>
}
