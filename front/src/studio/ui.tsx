import { useEffect, useId, useRef } from 'react'
import type { ReactNode, RefObject } from 'react'
import { t } from '../lang/index.ts'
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
