import { message, shownNumber, typedNumber } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import { readDecimal } from '../studio/grid.ts'
import { readValue, showValue } from './draft.ts'
import type { Answers, Entry } from './draft.ts'

export type Saved = NonNullable<Answers['discharge_m3_s']>
type Points = [seconds: number, value: number][]

const separators = /([\t;\r\n]+)/u
const readable = (cell: string) => Number.isFinite(readDecimal(cell))
/** A cell as `typedNumber` keeps it, without the quotes of a CSV file around it. */
function typedCell(cell: string) {
  const bare = cell.replace(/^\s*"([^"]*)"\s*$/u, '$1')
  return readable(typedNumber(bare)) ? typedNumber(bare) : bare
}
/** A table as typed, its numbers read in the language of the moment. Every cell before and after the change, which
 * ends at the caret, keeps what it was in `stored`: another language never reads it again. */
export function typedTable(text: string, stored = '', shown = '', caret = text.length) {
  const [now, before, old] = [text, shown, stored].map(table => table.split(separators)) as [string[], string[], string[]]
  const most = Math.min(now.length, before.length)
  let [head, tail, start] = [0, 0, text.length]
  while (tail < most && now.at(-1 - tail) === before.at(-1 - tail) && (start -= now.at(-1 - tail)!.length) >= caret) tail++
  while (head < most - tail && now[head] === before[head]) head++
  return now.map((cell, at) => at < head ? old[at]! : at >= now.length - tail ? old.at(at - now.length)! : typedCell(cell)).join('')
}
export const shownTable = (text: string) => text.split(separators).map(cell => readable(cell) ? shownNumber(cell) : cell).join('')

/** A CSV file with commas, when its titles show them and every line then has two cells. Otherwise the text as it is. */
export function pasted(text: string) {
  const lines = text.split(/[\r\n]+/u).filter(line => line.trim())
  const clear = /^"?\p{L}[^,]*,"?\p{L}/u.test(lines[0] ?? '') && lines.every(line => /^("[^",]*"|[^",\t;]+),("[^",]*"|[^",\t;]+)$/u.test(line))
  return clear && lines.length > 1 ? text.replaceAll(',', ';') : text
}

const units: [number, RegExp][] = [[3600, /(?<!\p{L})(h|hrs?|hours?|heures?)(?!\p{L})/iu], [60, /(?<!\p{L})(mins?|minutes?)(?!\p{L})/iu], [1, /(?<!\p{L})(s|sec|seconds?|secondes?)(?!\p{L})/iu]]
/** True when the title of the times names other units than this one. */
export function otherUnit(titles: string, unit: number) {
  const named = units.filter(([, word]) => word.test(titles.split(' ; ')[0]!)).map(([size]) => size)
  return named.length > 0 && !named.includes(unit)
}

/** The exact product of a readable number, then the nearest double. Any other rounding could hide a short series. */
function times(text: string, unit: number) {
  const [, whole = '', part = '', power = '0'] = /^\+?(-?\d*)\.?(\d*)(?:e(.+))?$/iu.exec(text.replace(/\s/gu, ''))!
  return Number(`${BigInt(whole + part) * BigInt(unit)}e${Number(power) - part.length}`)
}

const date = /^\d{1,4}[-/.]\d{1,2}[-/.]\d{1,4}|^\d{1,2}:\d{2}|^\d{4}-\d{2}/u

/** Two columns, a time in this unit then a value. The first line that cannot be read stops everything. */
export function readTable(text: string, unit: number, least = -Infinity): { points: Points; titles?: string; wrong?: string } {
  const points: Points = []
  let titles: string | undefined
  for (const [index, line] of text.split(/\r\n|\r|\n/u).entries()) {
    const cells = line.split(/[\t;]/u).map(cell => cell.trim())
    while (cells.at(-1) === '') cells.pop()
    if (!cells.length) continue
    const stop = (why: (texts: Texts) => string) => ({ points: [], titles, wrong: message(texts => `${texts.draft.curve.line(index + 1, cells.join(' ; '))} ${why(texts)}`) })
    if (!points.length && titles === undefined && cells.length === 2 && cells.every(cell => /^[\p{L}(]/u.test(cell))) {
      titles = cells.join(' ; ')
      continue
    }
    if (date.test(cells[0]!)) return stop(({ draft }) => draft.curve.dates)
    if (cells.length !== 2) return stop(({ draft }) => draft.curve.columns)
    const other = () => cells.some(cell => cell.includes(',') && readable(typedNumber(cell)))
    if (!cells.every(readable)) return stop(({ draft }) => other() ? draft.curve.retype : draft.refused.number)
    const [seconds, value] = [times(cells[0]!, unit), readDecimal(cells[1]!)]
    const last = points.at(-1)
    if (!last && seconds !== 0) return stop(({ draft }) => draft.curve.start)
    if (last && seconds <= last[0]) return stop(({ draft }) => draft.curve.later)
    if (value < least) return stop(({ draft }) => draft.curve.negative)
    points.push([seconds, value])
  }
  return { points, titles }
}

/** What the boxes hold for a saved answer, in the largest unit that gives each time two decimals at most. */
export function typedCurve(saved?: Saved): Record<string, string> {
  if (saved === undefined) return {}
  if (typeof saved === 'number') return { mode: 'constant', value: showValue(saved) }
  const unit = [3600, 60].find(size => saved.series.every(([seconds]) => seconds! * 100 % size === 0)) ?? 1
  return { mode: 'series', unit: String(unit), text: saved.series.map(([seconds, value]) => `${seconds! / unit}\t${value}`).join('\n') }
}

/** One value or the pasted series, with what is missing or wrong. */
export function readCurve(typed: Record<string, string>, label: (texts: Texts) => string, least?: number): Entry {
  const incomplete = { typed, wrong: message(texts => texts.draft.refused.incomplete(label(texts))) }
  if (typed.mode !== 'series') {
    const read = readValue(typed.value ?? '')
    return read.value === null ? incomplete : { ...read, typed }
  }
  const { points, wrong } = readTable(typed.text ?? '', Number(typed.unit ?? 3600), least)
  if (wrong) return { typed, wrong }
  return points.length ? { typed, value: { series: points } } : incomplete
}
