import { useId, useRef, useState } from 'react'
import type { SubmitEvent } from 'react'
import { errorMessage } from './api.ts'
import type { Study } from './api.ts'
import { Icon } from './Icon.tsx'
import { routeHref } from './screens.ts'
import { saveVariant, variantNameIssue } from './study-tools.ts'
import { Dialog } from './ui.tsx'
import './study-tools.css'

export function CopyVariant({ study }: { study: Study }) {
  const [open, setOpen] = useState(false)
  const [busy, setBusy] = useState(false)
  const [name, setName] = useState('')
  const [issue, setIssue] = useState('')
  const fieldId = useId()
  const statusId = useId()
  const inputRef = useRef<HTMLInputElement>(null)

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()
    if (busy) return
    const invalid = variantNameIssue(name, study.name)
    setIssue(invalid)
    if (invalid) {
      inputRef.current?.focus()
      return
    }
    setBusy(true)
    try {
      const saved = await saveVariant(study, name)
      setOpen(false)
      window.location.hash = routeHref('study', saved.id)
    } catch (error) {
      setIssue(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  return <>
    <button className="button" type="button" data-catalogue="F-PRJ-009" onClick={() => {
      setName(`${[...study.name.trim()].slice(0, 152).join('')} variant`)
      setIssue('')
      setOpen(true)
    }}><Icon name="layers" /> Copy as variant</button>
    {open && <Dialog title="Copy as variant" close={() => setOpen(false)} closeDisabled={busy} initialFocus={inputRef}>
      <form className="dialog-body variant-form" onSubmit={submit}>
        <p>Save a separate copy of <strong>{study.name}</strong> for editing and running in preparation.</p>
        <label htmlFor={fieldId}>Variant name</label>
        <input id={fieldId} ref={inputRef} value={name} onChange={event => {
          setName(event.currentTarget.value)
          setIssue('')
        }} readOnly={busy} aria-invalid={Boolean(issue)} aria-describedby={issue ? statusId : undefined}
          onFocus={event => event.currentTarget.select()} />
        {issue && <p id={statusId} className="inline-error" role="alert">{issue}</p>}
        <div className="dialog-actions">
          <button type="submit" className="button primary" aria-disabled={busy}>
            <Icon name="layers" /> {busy ? 'Creating variant…' : 'Create variant'}
          </button>
        </div>
        {busy && <span className="visually-hidden" role="status">Saving the variant locally.</span>}
      </form>
    </Dialog>}
  </>
}
