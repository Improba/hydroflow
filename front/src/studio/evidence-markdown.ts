import type { EvidenceDocument } from './api.ts'

export type Inline =
  | { kind: 'text' | 'strong' | 'emphasis' | 'code'; text: string }
  | { kind: 'reference'; text: string; target: string }
  | { kind: 'break' }

export type Block =
  | { kind: 'heading'; level: number; text: string }
  | { kind: 'paragraph' | 'code'; text: string }
  | { kind: 'ordered-list' | 'unordered-list'; items: string[] }
  | { kind: 'table'; headers: string[]; rows: string[][] }

const tokens = /!?\[([^\]\n]+)\]\(((?:[^()\s]|\([^()\n]*\))+)\)|`([^`\n]+)`|\*\*([^*\n]+)\*\*|\*([^*\n]+)\*|<br\s*\/?>| {2,}\n/g
const heading = /^(#{1,6})[ \t]+(.+)$/
const fence = /^```/
const listItem = /^ {0,3}([-*+]\s+|\d+\.\s+)(\S.*)$/
const tableDivider = /^\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?$/

function prose(value: string) {
  return value.replaceAll('\n', ' ').replaceAll('&#40;', '(').replaceAll('&#41;', ')')
}

export function evidenceInline(source: string): Inline[] {
  const result: Inline[] = []
  let end = 0
  for (const token of source.matchAll(tokens)) {
    const [raw, label, target, code, strong, emphasis] = token
    if (token.index > end) result.push({ kind: 'text', text: prose(source.slice(end, token.index)) })
    if (label !== undefined && target !== undefined) result.push({ kind: 'reference', text: prose(label), target })
    else if (code !== undefined) result.push({ kind: 'code', text: code })
    else if (strong !== undefined) result.push({ kind: 'strong', text: prose(strong) })
    else if (emphasis !== undefined) result.push({ kind: 'emphasis', text: prose(emphasis) })
    else result.push({ kind: 'break' })
    end = token.index + raw.length
  }
  if (end < source.length) result.push({ kind: 'text', text: prose(source.slice(end)) })
  return result
}

const cells = (line: string) => line.trim().replace(/^\||\|$/g, '').split('|').map(cell => cell.trim())

export function evidenceBlocks(source: string): Block[] {
  const result: Block[] = []
  const lines = source.split(/\r?\n/)
  const beginsTable = (index: number) => lines[index]?.startsWith('|') && tableDivider.test(lines[index + 1] ?? '')
  let index = 0
  while (index < lines.length) {
    const line = lines[index] ?? ''
    const parsedHeading = heading.exec(line)
    const parsedList = listItem.exec(line)
    index += 1
    if (!line.trim()) continue
    if (parsedHeading) {
      result.push({ kind: 'heading', level: parsedHeading[1]?.length ?? 1, text: parsedHeading[2] ?? '' })
    } else if (fence.test(line)) {
      const start = index
      while (index < lines.length && !fence.test(lines[index] ?? '')) index++
      result.push({ kind: 'code', text: lines.slice(start, index).join('\n') })
      index++
    } else if (beginsTable(index - 1)) {
      const headers = cells(line)
      index++
      const start = index
      while (lines[index]?.startsWith('|')) index++
      result.push({ kind: 'table', headers, rows: lines.slice(start, index).map(cells) })
    } else if (parsedList) {
      const ordered = /^\d/.test(parsedList[1] ?? '')
      const items = [parsedList[2] ?? '']
      let continuation = lines[index]
      while (continuation?.trim()) {
        const item = listItem.exec(continuation)
        if (item && /^\d/.test(item[1] ?? '') === ordered) items.push(item[2] ?? '')
        else if (!item && /^ {2,}\S/.test(continuation)) items[items.length - 1] += `\n${continuation.trimStart()}`
        else break
        index++
        continuation = lines[index]
      }
      result.push({ kind: ordered ? 'ordered-list' : 'unordered-list', items })
    } else {
      const start = index - 1
      while (index < lines.length) {
        const continuation = lines[index] ?? ''
        if (!continuation.trim() || heading.test(continuation) || fence.test(continuation)
          || listItem.test(continuation) || beginsTable(index)) break
        index++
      }
      result.push({ kind: 'paragraph', text: lines.slice(start, index).join('\n') })
    }
  }
  return result
}

const localReferences = new Map<string, EvidenceDocument>([
  ['/docs/science/models/shallow-water-2d.md', 'sheet'],
  ['/docs/science/limits.md', 'limits'],
  ['/docs/science/validation.md', 'matrix'],
  ['/validation/reports/gates/d1/evidence/etendu.json', 'report'],
])

export function linkedEvidence(source: string, target: string) {
  if (target.startsWith('#')) return undefined
  const origin = 'https://hydroflow.invalid'
  try {
    const url = new URL(target, new URL(`/${source}`, origin))
    return url.origin === origin ? localReferences.get(url.pathname) : undefined
  } catch {
    return undefined
  }
}
