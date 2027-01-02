import { message, shownNumber, typedNumber } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import { readDecimal } from '../studio/grid.ts'
import { readValue, showValue } from './draft.ts'
import type { Answers, Entry } from './draft.ts'

export type Saved = NonNullable<Answers['discharge_m3_s']>
type Points = [seconds: number, value: number][]

/** Changes the cells that hold a number and leaves every other text as it is. */
function eachCell(table: string, change: (cell: string) => string) {
  const readable = (cell: string) => Number.isFinite(readDecimal(cell))
  return table.split(/([\t;\r\n]+)/u).map(cell => readable(cell) || readable(change(cell)) ? change(cell) : cell).join('')
}
/** A pasted table as `typedNumber` keeps each number. A change of language then never reads it again. */
export const typedTable = (text: string) => eachCell(text.replaceAll('"', ''), typedNumber)
export const shownTable = (text: string) => eachCell(text, shownNumber)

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
    const [time, value] = cells.map(readDecimal) as [number, number]
    if (!Number.isFinite(time) || !Number.isFinite(value)) return stop(({ draft }) => draft.refused.number)
    // Hours and minutes give whole milliseconds.
    const seconds = Math.round(time * unit * 1000) / 1000
    const last = points.at(-1)
    if (!last && seconds !== 0) return stop(({ draft }) => draft.curve.start)
    if (last && seconds <= last[0]) return stop(({ draft }) => draft.curve.later)
    if (value < least) return stop(({ draft }) => draft.curve.negative)
    points.push([seconds, value])
  }
  return { points, titles }
}

/** What the boxes hold for a saved answer, in hours unless only minutes give short numbers. */
export function typedCurve(saved?: Saved): Record<string, string> {
  if (saved === undefined) return {}
  if (typeof saved === 'number') return { mode: 'constant', value: showValue(saved) }
  const unit = saved.series.every(([seconds]) => seconds! % 36 === 0) ? 3600 : 60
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
