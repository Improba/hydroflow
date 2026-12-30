import { useState } from 'react'
import { qualityLabels } from '../prepare/run-api.ts'
import { errorMessage } from './api.ts'
import type { Archive } from './api.ts'
import { Icon } from './Icon.tsx'
import { prepareExport } from './study-tools.ts'
import type { ExportKind, ExportReference } from './study-tools.ts'
import { Dialog } from './ui.tsx'
import './study-tools.css'

const formats = [
  { kind: 'series', label: 'Series CSV', download: 'Download series CSV', icon: 'signal', feature: 'F-CMP-003',
    detail: 'Diagnostic, probe and section time series.' },
  { kind: 'fields', label: 'Fields Zarr', download: 'Download fields Zarr', icon: 'grid', feature: 'F-CMP-004',
    detail: 'ZIP containing the computed fields in Zarr v3.' },
  { kind: 'study', label: 'Replay package', download: 'Download replay package', icon: 'archive', feature: 'F-CMP-005',
    detail: 'ZIP containing the resolved study, input references and verified run archive.' },
] as const

export function RunExports({ record }: { record: Archive }) {
  const [open, setOpen] = useState(false)
  const [pending, setPending] = useState<ExportKind>()
  const [exports, setExports] = useState<Partial<Record<ExportKind, ExportReference>>>({})
  const [issue, setIssue] = useState<{ kind: ExportKind; message: string }>()
  const [status, setStatus] = useState('')
  const quality = qualityLabels[record.quality]

  async function prepare(format: typeof formats[number]) {
    if (pending) return
    setPending(format.kind)
    setIssue(undefined)
    setStatus(`Preparing ${format.label}…`)
    try {
      const reference = await prepareExport(record, format.kind)
      setExports(previous => ({ ...previous, [format.kind]: reference }))
      setStatus(`${format.label} is ready to download.`)
    } catch (error) {
      setIssue({ kind: format.kind, message: errorMessage(error) })
      setStatus('')
    } finally {
      setPending(undefined)
    }
  }

  return <>
    <button className="button" type="button" data-catalogue="F-CMP-003 F-CMP-004 F-CMP-005"
      onClick={() => setOpen(true)}><Icon name="archive" /> Export</button>
    {open && <Dialog title="Export run" close={() => setOpen(false)}>
      <div className="dialog-body run-exports">
        <div className="export-context">
          <strong>{record.study.name}</strong>
          <code>{record.manifest.run_id}</code>
          <span className="text-chip" data-quality={record.quality}>{quality}</span>
        </div>
        <ul className="export-formats">{formats.map(format => {
          const reference = exports[format.kind]
          const unavailable = format.kind === 'fields' && record.frame_count === 0
          return <li key={format.kind} data-catalogue={format.feature}>
            <p>{unavailable ? 'No saved field frames are available.' : format.detail}</p>
            <button type="button" className="button" aria-disabled={Boolean(pending) || undefined} disabled={unavailable}
              onClick={() => void prepare(format)}><Icon name={format.icon} /> {format.label}</button>
            {reference && <a className="button primary" href={reference.download_path} download>
              <Icon name="arrow" /> {format.download}
            </a>}
            {issue?.kind === format.kind && <p className="inline-error" role="alert">{issue.message}</p>}
          </li>
        })}</ul>
        <p role="status" className="export-status">{status}</p>
      </div>
    </Dialog>}
  </>
}
