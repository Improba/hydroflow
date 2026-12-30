import { useCallback, useState } from 'react'
import { evidence } from './api.ts'
import type { EvidenceDocument } from './api.ts'
import { evidenceBlocks, evidenceInline, linkedEvidence } from './evidence-markdown.ts'
import { Icon } from './Icon.tsx'
import { Dialog, Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const documentTitles: Record<EvidenceDocument, string> = {
  sheet: '2D model sheet', limits: 'Model limits', matrix: 'Validation matrix', report: 'Validation report',
}

type OpenDocument = (document: EvidenceDocument) => void

function EvidenceArticle({ content, source, document, open }: {
  content: string; source: string; document: EvidenceDocument; open: OpenDocument
}) {
  function inline(text: string) {
    return evidenceInline(text).map((token, index) => {
      switch (token.kind) {
        case 'text': return token.text
        case 'strong': return <strong key={index}>{token.text}</strong>
        case 'emphasis': return <em key={index}>{token.text}</em>
        case 'code': return <code key={index}>{token.text}</code>
        case 'break': return <br key={index} />
        case 'reference': {
          const destination = linkedEvidence(source, token.target)
          return destination && destination !== document
            ? <button className="document-link" type="button" key={index} onClick={() => open(destination)}>{token.text}</button>
            : <span className="document-reference" key={index}>{token.text}</span>
        }
      }
    })
  }

  return <article className="evidence-document">
    {evidenceBlocks(content).map((block, index) => {
      switch (block.kind) {
        case 'heading': {
          const Heading = block.level === 1 ? 'h3' : block.level === 2 ? 'h4' : 'h5'
          return <Heading key={index}>{inline(block.text)}</Heading>
        }
        case 'paragraph': return <p key={index}>{inline(block.text)}</p>
        case 'code': return <pre key={index}><code>{block.text}</code></pre>
        case 'ordered-list':
        case 'unordered-list': {
          const List = block.kind === 'ordered-list' ? 'ol' : 'ul'
          return <List key={index}>{block.items.map((item, row) => <li key={row}>{inline(item)}</li>)}</List>
        }
        case 'table': return <div key={index} className="evidence-table" tabIndex={0} role="region" aria-label="Scrollable evidence table">
          <table><thead><tr>{block.headers.map((cell, column) => <th key={column} scope="col">{inline(cell)}</th>)}</tr></thead>
            <tbody>{block.rows.map((row, rowIndex) => <tr key={rowIndex}>
              {block.headers.map((_, column) => <td key={column}>{inline(row[column] ?? '')}</td>)}
            </tr>)}</tbody>
          </table>
        </div>
      }
    })}
  </article>
}

export function EvidenceViewer({ active, close, open }: { active: EvidenceDocument; close: () => void; open: OpenDocument }) {
  const load = useCallback((signal: AbortSignal) => evidence(active, signal), [active])
  const { resource, refresh } = useResource(load)
  return <Dialog title={documentTitles[active]} close={close} className="evidence-dialog" closeText="Close">
    <div className="dialog-body evidence-body" key={active}>
      {resource.kind === 'loading' && <Message title="Loading model evidence…" loading />}
      {resource.kind === 'error' && <Message title="Could not load evidence" error><p>{resource.message}</p>
        <button type="button" className="button" onClick={refresh}>Retry</button></Message>}
      {resource.kind === 'ready' && <>
        <p className="doc-source">{resource.value.source}</p>
        {active === 'limits' && <section className="evidence-summary" aria-labelledby="scope-summary">
          <h3 id="scope-summary"><Icon name="limits" /> Applicability at a glance</h3>
          <p>The 2D model assumes hydrostatic pressure and a fixed bed. It averages horizontal velocity over the water depth.
            Thin fronts can spread across cells, and the reported time of first wetting depends on the time step and dry-depth threshold.
            A small volume residual can still accompany large local errors.</p>
        </section>}
        {resource.value.media_type === 'text/markdown'
          ? <EvidenceArticle content={resource.value.content} source={resource.value.source} document={active} open={open} />
          : <pre className="evidence-raw">{resource.value.content}</pre>}
      </>}
    </div>
  </Dialog>
}

export function EvidenceLinks() {
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <section className="evidence-links" aria-labelledby="evidence-heading">
    <h3 id="evidence-heading">Model evidence</h3>
    {(Object.keys(documentTitles) as EvidenceDocument[]).map(document => (
      <button type="button" key={document} onClick={() => setActive(document)}>
        <Icon name="file" /> {documentTitles[document]} <Icon name="chevron" />
      </button>
    ))}
    {active && <EvidenceViewer active={active} close={() => setActive(null)} open={setActive} />}
  </section>
}
