import { useEffect, useRef } from 'react'
import type { ReactNode } from 'react'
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

export function Dialog({ title, close, children, className = '', closeText }: {
  title: string; close: () => void; children: ReactNode; className?: string; closeText?: string
}) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const dialog = ref.current
    dialog?.showModal()
    return () => dialog?.close()
  }, [])
  return (
    <dialog ref={ref} className={`dialog ${className}`} aria-labelledby="dialog-title" onCancel={event => {
      event.preventDefault()
      close()
    }}>
      <div className="dialog-header">
        <h2 id="dialog-title">{title}</h2>
        <button type="button" className={closeText ? 'button dialog-close' : 'icon-button'} aria-label="Close dialog" onClick={close}>
          <Icon name="close" /> {closeText}
        </button>
      </div>
      {children}
    </dialog>
  )
}
