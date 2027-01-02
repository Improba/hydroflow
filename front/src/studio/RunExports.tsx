import { useState } from 'react'
import { message, say, t } from '../lang/index.ts'
import { errorMessage } from './api.ts'
import type { Archive } from './api.ts'
import { Icon } from './Icon.tsx'
import { prepareExport } from './study-tools.ts'
import type { ExportKind, ExportReference } from './study-tools.ts'
import { Dialog } from './ui.tsx'
import './study-tools.css'

const formats = [
  { kind: 'series', icon: 'signal', feature: 'F-CMP-003' },
  { kind: 'fields', icon: 'grid', feature: 'F-CMP-004' },
  { kind: 'study', icon: 'archive', feature: 'F-CMP-005' },
] as const

export function RunExports({ record }: { record: Archive }) {
  const [open, setOpen] = useState(false)
  const [pending, setPending] = useState<ExportKind>()
  const [exports, setExports] = useState<Partial<Record<ExportKind, ExportReference>>>({})
  const [issue, setIssue] = useState<{ kind: ExportKind; message: string }>()
  const [status, setStatus] = useState('')
  const s = t().runs.export

  async function prepare(format: typeof formats[number]) {
    if (pending) return
    setPending(format.kind)
    setIssue(undefined)
    setStatus(message(({ runs: { export: of } }) => of.preparing(of.formats[format.kind].label)))
    try {
      const reference = await prepareExport(record, format.kind)
      setExports(previous => ({ ...previous, [format.kind]: reference }))
      setStatus(message(({ runs: { export: of } }) => of.ready(of.formats[format.kind].label)))
    } catch (error) {
      setIssue({ kind: format.kind, message: errorMessage(error) })
      setStatus('')
    } finally {
      setPending(undefined)
    }
  }

  return <>
    <button className="button" type="button" data-catalogue="F-CMP-003 F-CMP-004 F-CMP-005"
      onClick={() => setOpen(true)}><Icon name="archive" /> {s.open}</button>
    {open && <Dialog title={s.title} close={() => setOpen(false)}>
      <div className="dialog-body run-exports">
        <div className="export-context">
          <strong>{record.study.name}</strong>
          <code>{record.manifest.run_id}</code>
          <span className="text-chip" data-quality={record.quality}>{t().common.quality[record.quality]}</span>
        </div>
        <ul className="export-formats">{formats.map(format => {
          const reference = exports[format.kind]
          const { label, detail, download } = s.formats[format.kind]
          const unavailable = format.kind === 'fields' && record.frame_count === 0
          return <li key={format.kind} data-catalogue={format.feature}>
            <p>{unavailable ? s.none : detail}</p>
            <button type="button" className="button" aria-disabled={Boolean(pending) || undefined} disabled={unavailable}
              onClick={() => void prepare(format)}><Icon name={format.icon} /> {label}</button>
            {reference && <a className="button primary" href={reference.download_path} download>
              <Icon name="arrow" /> {download}
            </a>}
            {issue?.kind === format.kind && <p className="inline-error" role="alert">{say(issue.message)}</p>}
          </li>
        })}</ul>
        <p role="status" className="export-status">{say(status)}</p>
      </div>
    </Dialog>}
  </>
}
