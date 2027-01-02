import { useCallback, useState } from 'react'
import { say, t } from '../lang/index.ts'
import { evidence } from './api.ts'
import type { EvidenceDocument } from './api.ts'
import { evidenceBlocks, evidenceInline, linkedEvidence } from './evidence-markdown.ts'
import { Icon } from './Icon.tsx'
import { Dialog, Message } from './ui.tsx'
import { useResource } from './useResource.ts'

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
        case 'table': return <div key={index} className="evidence-table" tabIndex={0} role="region" aria-label={t().workspace.evidence.table}>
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
  const { workspace: { evidence: s }, common } = t()
  const load = useCallback((signal: AbortSignal) => evidence(active, signal), [active])
  const { resource, refresh } = useResource(load)
  return <Dialog title={s.titles[active]} close={close} className="evidence-dialog" closeText={common.close}>
    <div className="dialog-body evidence-body" key={active}>
      {resource.kind === 'loading' && <Message title={s.loading} loading />}
      {resource.kind === 'error' && <Message title={s.failed} error><p>{say(resource.message)}</p>
        <button type="button" className="button" onClick={refresh}>{common.retry}</button></Message>}
      {resource.kind === 'ready' && <>
        <p className="doc-source">{resource.value.source}</p>
        {active === 'limits' && <section className="evidence-summary" aria-labelledby="scope-summary">
          <h3 id="scope-summary"><Icon name="limits" /> {s.glance}</h3>
          <p>{s.summary}</p>
        </section>}
        {resource.value.media_type === 'text/markdown'
          ? <EvidenceArticle content={resource.value.content} source={resource.value.source} document={active} open={open} />
          : <pre className="evidence-raw">{resource.value.content}</pre>}
      </>}
    </div>
  </Dialog>
}

export function EvidenceLinks() {
  const s = t().workspace.evidence
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <section className="evidence-links" aria-labelledby="evidence-heading">
    <h3 id="evidence-heading">{s.heading}</h3>
    {(Object.keys(s.titles) as EvidenceDocument[]).map(document => (
      <button type="button" key={document} onClick={() => setActive(document)}>
        <Icon name="file" /> {s.titles[document]} <Icon name="chevron" />
      </button>
    ))}
    {active && <EvidenceViewer active={active} close={() => setActive(null)} open={setActive} />}
  </section>
}
