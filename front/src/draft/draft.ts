import type { components } from '../generated/openapi.ts'
import { ApiError, errorMessage, json } from '../studio/api.ts'
import { number, readDecimal } from '../studio/grid.ts'
import { texts } from './texts.ts'

type Schemas = components['schemas']
type Answers = Schemas['InputDraftAnswers']
export type AnswerName = keyof Answers
export type DraftView = Omit<Schemas['OutputDraftView'], 'answers'> & {
  answers: { [Name in AnswerName]?: NonNullable<Answers[Name]> }
}
export type Finished = Schemas['OutputFinishedDraft']
export type PlaceReading = Schemas['OutputPlaceReading']
export type Outcome = { kind: 'saved' } | { kind: 'refused'; message: string } | { kind: 'changed'; answers: AnswerName[] }

export const steps = {
  ground: ['terrain', 'bed'],
  water: ['river', 'discharge_m3_s', 'river_slope', 'outlet', 'outflow', 'start'],
  friction: ['friction'],
  question: ['duration_s', 'depth_threshold_m', 'places'],
  run: [],
} satisfies Record<string, AnswerName[]>
export type StepName = keyof typeof steps
export const stepNames = Object.keys(steps) as StepName[]

export function stepOf(answer: string) {
  return stepNames.find(step => (steps[step] as string[]).includes(answer))
}

/** The first step that still needs an answer. */
export function resumeStep(view: DraftView | null): StepName {
  if (!view) return 'ground'
  return stepNames.find(step => view.missing.some(item => stepOf(item.answer) === step)) ?? 'run'
}

/** A message of the server without its keys and codes. */
export function plain(message: string) {
  const own = message.replace(/ \(HTTP \d+\)$/u, '').replace(/^Correct \w+: /u, '').replace(/\.? Nothing was saved\.$/u, '.')
  return texts.refused.server.find(([pattern]) => pattern.test(own))?.[1] ?? own.charAt(0).toUpperCase() + own.slice(1)
}

type Call = <T>(path: string, body: unknown) => Promise<T>
const send: Call = (path, body) => json(`/api/v1/drafts${path}`, undefined, JSON.stringify(body))

/** The draft of the server. Changes go one at a time, each with the version last seen. */
export class DraftSession {
  view: DraftView | null = null
  private queue: Promise<unknown> = Promise.resolve()
  private changes = 0
  private readonly call: Call
  constructor(call: Call = send) { this.call = call }

  private next<T>(work: () => Promise<T>) {
    const result = this.queue.then(work)
    this.queue = result.catch(() => undefined)
    return result
  }

  private async reread(id: string): Promise<AnswerName[] | null> {
    const before = this.view
    this.view = await this.call<DraftView>('/read', { draft_id: id })
    if (before?.draft_id !== id || before.version === this.view.version) return null
    this.changes++
    const { answers } = this.view
    return (Object.keys(texts.answers) as AnswerName[])
      .filter(name => JSON.stringify(answers[name]) !== JSON.stringify(before.answers[name]))
  }

  /** Returns what somebody else changed, or null. */
  read(id: string) {
    return this.next(() => this.reread(id))
  }

  answer(answers: Answers): Promise<Outcome> {
    const seen = this.changes
    return this.next(async () => {
      const { view } = this
      // The person has not seen what changed since this was typed.
      if (seen !== this.changes) return { kind: 'changed', answers: [] }
      try {
        this.view = await this.call<DraftView>(view ? '/answer' : '',
          view ? { draft_id: view.draft_id, version: view.version, answers } : { answers })
        return { kind: 'saved' }
      } catch (error) {
        if (view && error instanceof ApiError && error.status === 409) {
          const changed = await this.reread(view.draft_id).catch(() => null)
          if (changed) return { kind: 'changed', answers: changed }
        }
        return { kind: 'refused', message: plain(errorMessage(error)) }
      }
    })
  }

  finish() {
    return this.next(() => this.call<Finished>('/finish', { draft_id: this.view?.draft_id, version: this.view?.version }))
  }
}

export type Field = { name: string; label: string; hint?: string; text?: boolean }
export type Option = { kind: string; label: string; fields: Field[] }

/** The answer typed, a message to correct it, or null while a box is empty. */
export function readChoice(tag: string, option: Option, typed: Record<string, string>) {
  const answer: Record<string, unknown> = { [tag]: option.kind }
  for (const { name, text } of option.fields) {
    const given = typed[name]?.trim()
    if (!given) return null
    const value = text ? given : readDecimal(given)
    if (Number.isNaN(value)) return texts.refused.number
    answer[name] = value
  }
  return answer
}

type Point = { x: number; y: number }

/** The edge nearest to both points and the part between them, or null far from every edge. */
export function reachBetween(ground: NonNullable<DraftView['ground']>, a: Point, b: Point): Schemas['InputReach'] | null {
  const { extent, cell_size_m: size } = ground
  const { min_easting_m: west, max_easting_m: east, min_northing_m: south, max_northing_m: north } = extent
  const distances = {
    north: 2 * north - a.y - b.y, south: a.y + b.y - 2 * south, west: a.x + b.x - 2 * west, east: 2 * east - a.x - b.x,
  }
  const edge = (['north', 'east', 'south', 'west'] as const).reduce((best, next) => distances[next] < distances[best] ? next : best)
  if (distances[edge] > Math.min(east - west, north - south) / 2) return null
  const [axis, low, high] = edge === 'north' || edge === 'south' ? ['x', west, east] as const : ['y', south, north] as const
  // The points are centres of cells.
  return { edge, from_m: Math.max(low, Math.min(a[axis], b[axis]) - size / 2), to_m: Math.min(high, Math.max(a[axis], b[axis]) + size / 2) }
}

export function duration(seconds: number) {
  if (seconds < 120) return `${Math.round(seconds)} s`
  const minutes = Math.round(seconds / 60)
  return minutes < 120 ? `${minutes} min` : `${Math.floor(minutes / 60)} h${minutes % 60 ? ` ${minutes % 60} min` : ''}`
}

/** How long a run may take, without more precision than an estimate has. */
export function estimated({ low, high }: { low: number; high: number }) {
  const { seconds, about, between } = texts.run
  if (high < 10) return seconds
  const [least, most] = [duration(low), duration(high)]
  if (high <= 1.5 * low) return about(duration((low + high) / 2))
  const unit = / \w+$/u.exec(most)![0]
  return between(least.endsWith(unit) && !least.includes('h ') ? least.slice(0, -unit.length) : least, most)
}

export function groundSize({ columns, rows, cell_size_m: size }: NonNullable<DraftView['ground']>) {
  return [columns * size, rows * size, size].map(number) as [string, string, string]
}

/** One line for a step, or null while an answer is missing. */
export function summary({ answers, ground, openings, missing }: DraftView, step: StepName) {
  if (!ground || missing.some(item => stepOf(item.answer) === step)) return null
  const { run } = texts
  if (step === 'ground') return run.ground(groundSize(ground).slice(0, 2).join(' × ') + ' m', answers.bed?.kind === 'bathymetry')
  if (step === 'friction') {
    return answers.friction?.kind === 'roughness' ? run.roughness(answers.friction.manning_n, answers.friction.source) : texts.friction.none
  }
  if (step === 'question') {
    return run.question(duration(answers.duration_s!), answers.depth_threshold_m!, answers.places!.length)
  }
  const [into, out] = ['river', 'outlet'].map(answer => {
    const open = openings.find(item => item.answer === answer)
    return open ? run.through(open.width_m, open.edge) : ''
  }) as [string, string]
  return run.water(answers.discharge_m3_s!, into, out, answers.start?.kind === 'water' ? run.wet(answers.start.level_m) : texts.water.dry)
}

/** What happened at a place, in one or two sentences. */
export function sentence(at: PlaceReading) {
  const { result } = texts
  const stopped = at.quality === 'complete' ? [] : [result.stopped(duration(at.elapsed_s))]
  if (at.max_depth_m == null || at.max_depth_time_s == null) return [result.dry, ...stopped].join(' ')
  const depth = at.max_depth_m < 0.01 ? result.film : `${at.max_depth_m.toFixed(2)} m`
  const highest = at.max_depth_time_s >= at.elapsed_s ? result.rising(depth) : result.highest(depth, duration(at.max_depth_time_s))
  const above = at.thresholds.map(({ depth_m, arrival_time_s: arrival, duration_s, open_at_end }) =>
    arrival == null ? result.never(depth_m) : (open_at_end ? result.open : result.above)(depth_m, duration(duration_s)))
  return [highest, ...above, ...stopped].join(' ')
}
