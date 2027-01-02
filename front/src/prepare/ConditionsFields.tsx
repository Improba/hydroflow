import { useState } from 'react'
import type { ReactNode } from 'react'
import { say, t } from '../lang/index.ts'

export function useConditionsDraft<T>(onPending: (pending: boolean) => void) {
  const [draft, setDraft] = useState<T>()
  const [error, setError] = useState('')

  function edit(value: T) {
    setDraft(value)
    setError('')
    onPending(true)
  }

  function discard() {
    setDraft(undefined)
    setError('')
    onPending(false)
  }

  function apply(commit: () => void) {
    try {
      commit()
      discard()
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason))
    }
  }

  return { draft, error, edit, discard, apply }
}

export function prefilled(id: string, rationale?: string) {
  return rationale ? {
    'data-default': 'true',
    'data-rationale': rationale,
    'aria-describedby': `${id}-reason`,
  } : {}
}

export function ConditionField({ id, label, rationale, children }: {
  id: string
  label: ReactNode
  rationale?: string
  children: ReactNode
}) {
  return <div className="editor-field conditions-field">
    <label htmlFor={id}>{label}</label>
    {children}
    {rationale && <small className="conditions-reason" id={`${id}-reason`}><strong>{t().conditions.prefilled}</strong> · {rationale}</small>}
  </div>
}

export function ConditionNumber({ id, label, rationale, value, edit }: {
  id: string
  label: ReactNode
  rationale?: string
  value: string
  edit: (value: string) => void
}) {
  return <ConditionField id={id} label={label} rationale={rationale}>
    <input id={id} type="text" inputMode="decimal" value={value}
      onChange={event => edit(event.target.value)} {...prefilled(id, rationale)} />
  </ConditionField>
}

export function ConditionActions({ label, error, apply, discard, focusId }: {
  label: string
  error: string
  apply: () => void
  discard: () => void
  focusId: string
}) {
  function finish(button: HTMLButtonElement, action: () => void) {
    action()
    requestAnimationFrame(() => {
      if (!button.isConnected && document.activeElement === document.body) document.getElementById(focusId)?.focus()
    })
  }

  return <div className="conditions-actions">
    {error && <p className="editor-error" role="alert">{say(error)}</p>}
    <div>
      <button type="button" className="button primary" onClick={event => finish(event.currentTarget, apply)}>{label}</button>
      <button type="button" className="button" onClick={event => finish(event.currentTarget, discard)}>{t().conditions.discard}</button>
    </div>
  </div>
}
