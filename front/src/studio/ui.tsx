import { useEffect, useId, useRef, useState } from 'react'
import type { ComponentProps, ReactNode, RefObject } from 'react'
import { currentLanguage, shownNumber, t, typedNumber } from '../lang/index.ts'
import { Icon } from './Icon.tsx'
import type { IconName } from './Icon.tsx'

export function Message({ title, children, icon = 'layers', error = false, loading = false }: {
  title: string; children?: ReactNode; icon?: IconName; error?: boolean; loading?: boolean
}) {
  return (
    <div className={`message${error ? ' message-error' : ''}`} role={error ? 'alert' : loading ? 'status' : undefined}>
      <span className={loading ? 'spinner' : 'message-icon'}>{!loading && <Icon name={error ? 'limits' : icon} />}</span>
      <strong>{title}</strong>
      {children}
    </div>
  )
}

export function Dialog({ title, close, children, className = '', closeText, closeDisabled = false, initialFocus }: {
  title: string; close: () => void; children: ReactNode; className?: string; closeText?: string; closeDisabled?: boolean
  initialFocus?: RefObject<HTMLElement | null>
}) {
  const ref = useRef<HTMLDialogElement>(null)
  const titleId = useId()
  useEffect(() => {
    const dialog = ref.current
    dialog?.showModal()
    initialFocus?.current?.focus()
    return () => dialog?.close()
  }, [initialFocus])
  return (
    <dialog ref={ref} className={`dialog ${className}`} aria-labelledby={titleId} onCancel={event => {
      event.preventDefault()
      if (!closeDisabled) close()
    }}>
      <div className="dialog-header">
        <h2 id={titleId}>{title}</h2>
        <button type="button" className={closeText ? 'button dialog-close' : 'icon-button'} aria-label={t().common.closeDialog}
          disabled={closeDisabled} onClick={close}>
          <Icon name="close" /> {closeText}
        </button>
      </div>
      {children}
    </dialog>
  )
}

type NumberInputProps = Omit<ComponentProps<'input'>, 'value' | 'onChange'> & { value?: string; initial?: string; change?: (value: string) => void }

/** Every box for a number. It gives the text as `typedNumber` keeps it, and a form reads that text under its name. */
export function NumberInput({ value: given, initial = '', change, name, ...input }: NumberInputProps) {
  const [typed, setTyped] = useState({ value: initial, text: '', language: '' })
  const value = given ?? typed.value
  const same = typed.value === value && typed.language === currentLanguage()
  return <><input type="text" inputMode="decimal" autoComplete="off" {...input} value={same ? typed.text : shownNumber(value)} onChange={event => {
    const text = event.currentTarget.value
    setTyped({ value: typedNumber(text), text, language: currentLanguage() })
    change?.(typedNumber(text))
  }} />{name && <input type="hidden" name={name} value={value} />}</>
}
