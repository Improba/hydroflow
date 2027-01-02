import type { components } from '../generated/openapi.ts'
import { duration, exact, format, isCode, message, plain, t, wholeDuration } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import { ApiError, errorMessage, json } from '../studio/api.ts'
import { number, readDecimal } from '../studio/grid.ts'

export { duration }
type Schemas = components['schemas']
export type Answers = Schemas['InputDraftAnswers']
export type AnswerName = keyof Answers
export type DraftView = Omit<Schemas['OutputDraftView'], 'answers'> & {
  answers: { [Name in AnswerName]?: NonNullable<Answers[Name]> }
}
export type Finished = Schemas['OutputFinishedDraft']
export type PlaceReading = Schemas['OutputPlaceReading']
/** What a person gives for an answer: the text of the boxes, and its value or what is wrong with it. Null removes the answer. */
export type Entry = { kind?: string; typed: Record<string, string>; value?: unknown; wrong?: string }
/** An entry not saved yet. It starts from the saved answer `base` and never replaces another one. */
export type Pending = Entry & { base: string; state: 'typing' | 'sending' | 'stopped'; message?: string; conflict?: boolean }
export type ChosenGround = NonNullable<Answers['terrain']>
type Make = (saved: DraftView['answers']) => unknown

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

const conflict = () => message(texts => texts.draft.refused.conflict)
const moved = () => message(texts => texts.draft.refused.moved)

type Call = <T>(path: string, body: unknown) => Promise<T>
const send: Call = (path, body) => json(`/api/v1/drafts${path}`, undefined, JSON.stringify(body))

/** The saved draft and what is not saved yet. Changes go one at a time, each with the version last seen. */
export class DraftSession {
  view: DraftView | null = null
  entries: Partial<Record<AnswerName, Pending>> = {}
  /** What somebody else changed, until the person has read it. */
  changed: AnswerName[] | null = null
  /** A ground that would leave answers outside, until the person decides. */
  warning: { ground: ChosenGround; lost: AnswerName[] } | null = null
  tick = 0
  private written: Partial<Record<AnswerName, { entry: Entry; saved: string }>> = {}
  private timers: Partial<Record<AnswerName, ReturnType<typeof setTimeout>>> = {}
  private listeners = new Set<() => void>()
  private queue: Promise<unknown> = Promise.resolve()
  private sending = 0
  private readonly call: Call
  private readonly pause: number
  constructor(call: Call = send, pause = 800) { this.call = call; this.pause = pause }

  subscribe = (listener: () => void) => {
    this.listeners.add(listener)
    return () => { this.listeners.delete(listener) }
  }
  private tell() {
    this.entries = { ...this.entries }
    this.tick++
    this.listeners.forEach(listener => listener())
  }
  private next<T>(work: () => Promise<T>) {
    const result = this.queue.then(work)
    this.queue = result.catch(() => undefined)
    return result
  }
  private saved(answer: AnswerName) { return JSON.stringify(this.view?.answers[answer] ?? null) }

  get busy() { return this.sending > 0 }
  get settled() { return !this.sending && !Object.keys(this.entries).length }
  get unsaved() { return (Object.keys(this.entries) as AnswerName[]).filter(name => this.entries[name]!.state === 'stopped') }

  /** The boxes to show: what is pending, or how the saved answer was written. */
  typed(answer: AnswerName): Entry | undefined {
    const written = this.written[answer]
    return this.entries[answer] ?? (written?.saved === this.saved(answer) ? written.entry : undefined)
  }

  /** Holds what was typed, and saves it after a short pause. */
  enter(answer: AnswerName, entry: Entry) {
    const { base = this.saved(answer), conflict } = this.entries[answer] ?? {}
    this.entries[answer] = { ...entry, base, conflict, state: 'typing' }
    clearTimeout(this.timers[answer])
    this.timers[answer] = setTimeout(() => void this.commit(answer, false), this.pause)
    this.tell()
  }

  /** Saves what was typed. Only a person who left the box can have meant to empty it. */
  async commit(answer: AnswerName, left = true) {
    clearTimeout(this.timers[answer])
    const entry = this.entries[answer]
    if (!entry || entry.state === 'sending') return false
    if (!this.sending && !entry.conflict && JSON.stringify(entry.value) === entry.base) {
      this.discard(answer)
      this.written[answer] = { entry, saved: entry.base }
      this.tell()
      return true
    }
    if (entry.value === undefined || (entry.value === null && !left)) return this.stop(entry, entry.wrong)
    return this.change(answer, () => entry.value, entry)
  }
  /** Back to the saved answer, written in the current language. */
  discard(answer: AnswerName) {
    clearTimeout(this.timers[answer])
    delete this.written[answer]
    delete this.entries[answer]
    this.tell()
  }
  /** The person has seen the other answer and keeps theirs. */
  keep(answer: AnswerName) {
    const entry = this.entries[answer]!
    entry.base = this.saved(answer)
    entry.conflict = false
    return answer === 'terrain' ? this.choose(entry.value as ChosenGround) : this.commit(answer)
  }
  private stop(entry: Pending, reason?: string) {
    entry.state = 'stopped'
    entry.message = entry.conflict ? conflict() : reason ?? message(texts => texts.draft.refused.waiting)
    this.tell()
    return false
  }

  /** Chooses a ground. The server says first what would fall outside, and then the person decides. `accepted` is what
   * the person agreed to lose. An answer given since then is asked about too. */
  async choose(ground: ChosenGround, accepted: AnswerName[] = []) {
    let lost: AnswerName[]
    try {
      lost = await this.next(() => this.lost(ground))
    } catch (error) {
      const entry: Pending = this.entries.terrain = { typed: {}, value: ground, base: this.saved('terrain'), state: 'stopped' }
      return this.stop(entry, errorMessage(error))
    }
    const asks = lost.some(name => !accepted.includes(name))
    this.warning = asks ? { ground, lost } : null
    if (asks) {
      this.discard('terrain')
      return false
    }
    this.enter('terrain', { typed: {}, value: ground })
    return this.commit('terrain')
  }
  keepGround() {
    this.warning = null
    this.tell()
  }
  private async lost(terrain: ChosenGround): Promise<AnswerName[]> {
    const { view } = this
    const aside: string[] = ['name', ...steps.ground]
    if (!view || Object.keys(view.answers).every(name => aside.includes(name))) return []
    this.sending++
    this.tell()
    try {
      const { missing } = await this.call<DraftView>('/answer', { draft_id: view.draft_id, version: view.version, answers: { terrain }, preview: true })
      return missing.map(item => item.answer as AnswerName).filter(name => name !== 'terrain' && !view.missing.some(item => item.answer === name))
    } catch (error) {
      if (!(error instanceof ApiError) || error.status !== 409 || !await this.reread(view.draft_id)) throw error
      return await this.lost(terrain)
    } finally {
      this.sending--
    }
  }

  /** Applies a change to the latest saved answer. */
  change(answer: AnswerName, make: Make, entry?: Pending) {
    if (entry) {
      clearTimeout(this.timers[answer])
      entry.state = 'sending'
    }
    this.sending++
    this.tell()
    return this.next(async () => {
      try {
        await this.put(answer, make, entry)
        const now = this.entries[answer]
        if (entry) this.written[answer] = { entry, saved: this.saved(answer) }
        if (entry && now === entry) delete this.entries[answer]
        else if (now) now.base = this.saved(answer)
        return true
      } catch (error) {
        return this.stop(entry ?? (this.entries[answer] ??= { typed: {}, base: this.saved(answer), state: 'stopped' }), errorMessage(error))
      } finally {
        this.sending--
        this.tell()
      }
    })
  }
  private async put(answer: AnswerName, make: Make, entry?: Pending) {
    for (;;) {
      const { view } = this
      // A place is added to the latest list, whoever changed it.
      if (entry && answer !== 'places' && entry.base !== this.saved(answer)) entry.conflict = true
      if (entry?.conflict) throw new Error(conflict())
      const answers = { [answer]: make(view?.answers ?? {}) }
      try {
        this.view = await this.call<DraftView>(view ? '/answer' : '', view ? { draft_id: view.draft_id, version: view.version, answers } : { answers })
        return
      } catch (error) {
        if (!view || !(error instanceof ApiError) || error.status !== 409 || !await this.reread(view.draft_id)) throw error
      }
    }
  }

  /** Reads the draft again. True when somebody else changed it. */
  read(id: string) { return this.next(() => this.reread(id)) }
  private async reread(id: string) {
    const before = this.view
    this.view = await this.call<DraftView>('/read', { draft_id: id })
    const { answers, version } = this.view
    const moved = before?.draft_id === id && before.version !== version
    if (moved) {
      const names = Object.keys(t().draft.answers) as AnswerName[]
      this.changed = names.filter(name => this.changed?.includes(name) || JSON.stringify(answers[name]) !== JSON.stringify(before.answers[name]))
      for (const name of names) {
        const entry = this.entries[name]
        if (!entry || name === 'places' || entry.base === this.saved(name)) continue
        entry.conflict = true
        this.stop(entry)
      }
    }
    this.tell()
    return moved
  }
  understood() {
    this.changed = null
    this.tell()
  }

  /** Finishes the version on screen, and nothing else. */
  finish(version: number) {
    return this.next(async () => {
      const { view } = this
      if (!view || !this.settled || view.version !== version) throw new Error(moved())
      try {
        return await this.call<Finished>('/finish', { draft_id: view.draft_id, version })
      } catch (error) {
        if (!(error instanceof ApiError) || error.status !== 409 || !await this.reread(view.draft_id)) throw error
        throw new Error(moved(), { cause: error })
      }
    })
  }
  /** True when the answers no longer give the study that was calculated. */
  async differs(study: string) {
    const { view } = this
    return !view || !this.settled || view.missing.length > 0 || (await this.finish(view.version)).resolved_study_sha256 !== study
  }
}

/** One box as typed. A unit multiplies the number, and the answer is then a whole number. */
export function readValue(value: string, text = false, unit?: number): Entry {
  const typed = { value, ...(unit ? { unit: String(unit) } : {}) }
  if (!value.trim()) return { typed, value: null }
  if (text) return { typed, value: value.trim() }
  const read = unit ? Math.round(readDecimal(value) * unit) : readDecimal(value)
  return Math.abs(read) < 1e10 ? { typed, value: read } : { typed, wrong: message(texts => texts.draft.refused.number) }
}
/** A saved answer as its box shows it. */
export function showValue(saved: string | number | undefined, unit = 1) {
  return String(typeof saved === 'number' ? saved / unit : saved ?? '')
}
/** Hours, minutes or seconds: the largest that gives a duration in a whole number. */
export const timeUnit = (seconds: number) => [3600, 60].find(unit => seconds % unit === 0) ?? 1
export const exactDuration = (seconds: number) => `${exact(seconds / timeUnit(seconds))} ${{ 3600: 'h', 60: 'min' }[timeUnit(seconds)] ?? 's'}`

/** What the server asks about a saved ground: it has too many cells. A ground with holes can be drawn. */
export const tooLarge = (view: DraftView) => !!view.ground
  && view.missing.some(item => item.answer === 'terrain' && !isCode(item.message, 'terrain_missing_cells'))

type Cell = { row: number; column: number }
/** The ground from one cell of the map to another, counted in whole cells. */
export function areaBetween({ extent: { min_easting_m: west, max_northing_m: north }, cell_size_m: size }: NonNullable<DraftView['ground']>, a: Cell, b: Cell) {
  return {
    min_easting_m: west + Math.min(a.column, b.column) * size, max_easting_m: west + (Math.max(a.column, b.column) + 1) * size,
    min_northing_m: north - (Math.max(a.row, b.row) + 1) * size, max_northing_m: north - Math.min(a.row, b.row) * size,
  }
}

/** The places that another ground left outside. They can only be removed together. */
export function outside({ ground, answers }: DraftView) {
  if (!ground) return []
  const { min_easting_m: west, max_easting_m: east, min_northing_m: south, max_northing_m: north } = ground.extent
  return (answers.places ?? []).filter(({ easting_m: x, northing_m: y }) => x < west || x > east || y < south || y > north)
}
type Place = NonNullable<DraftView['answers']['places']>[number]
/** The saved places without the removed ones. One that was moved meanwhile stays. */
export function without(saved: Place[] | null | undefined, removed: Place[]) {
  return (saved ?? []).filter(place => !removed.some(({ name, easting_m, northing_m }) =>
    name === place.name && easting_m === place.easting_m && northing_m === place.northing_m))
}

export type Field = { name: string; label: (texts: Texts) => string; hint?: string; text?: boolean }
/** `read` reads the `boxes` of an answer that `fields` cannot describe. */
export type Option = { kind: string; label: string; note?: string; fields: Field[]; read?: (typed: Record<string, string>) => Entry; boxes?: Record<string, string> }

/** The boxes of a saved choice. They stay when another one is chosen. */
export const typedChoice = (saved: object = {}, boxes?: Record<string, string>) =>
  boxes ?? Object.fromEntries(Object.entries(saved).map(([name, value]) => [name, showValue(value as string | number)]))

/** The boxes of a choice as typed, with what is missing or wrong. */
export function readChoice(tag: string, option: Option, typed: Record<string, string>): Entry {
  const entry = { kind: option.kind, typed }
  const value: Record<string, unknown> = { [tag]: option.kind }
  for (const { name, label, text } of option.fields) {
    const read = readValue(typed[name] ?? '', text)
    if (read.value == null) return { ...entry, wrong: read.wrong ?? message(texts => texts.draft.refused.incomplete(label(texts))) }
    value[name] = read.value
  }
  return { ...entry, value }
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

const rough = (seconds: number) => duration(seconds < 120 ? Math.round(seconds) : Math.round(seconds / 60) * 60)

/** How long a run may take, without more precision than an estimate has. */
export function estimated({ low, high }: { low: number; high: number }) {
  const { seconds, about, between } = t().draft.run
  if (high < 10) return seconds
  const [least, most] = [rough(low), rough(high)]
  if (high <= 1.5 * low) return about(rough((low + high) / 2))
  const unit = / \w+$/u.exec(most)![0]
  return between(least.endsWith(unit) && !least.includes('h ') ? least.slice(0, -unit.length) : least, most)
}

export function groundSize({ columns, rows, cell_size_m: size }: NonNullable<DraftView['ground']>) {
  return [columns * size, rows * size, size].map(number) as [string, string, string]
}

/** The water that came in, to three digits. */
export function volume(cubicMetres: number) {
  const digits = (value: number) => format(value, { maximumSignificantDigits: 3 })
  const { millions } = t().draft.curve
  return cubicMetres < 1e6 ? `${digits(cubicMetres)} m³` : millions(digits(cubicMetres / 1e6))
}

/** The water that came in where a known level lets it out. The river brings its exact volume, and the rest is this. */
export function returnedWater({ answers, curves }: DraftView, inflow = 0) {
  const river = answers.outflow?.kind === 'level' ? curves.find(curve => curve.answer === 'discharge_m3_s')?.volume_m3 : null
  return river == null || inflow - river <= 1e-6 * inflow ? null : [volume(inflow - river), volume(river)] as const
}

/** What a value does during the study, in the middle of a sentence. */
export function curveText({ answer, lowest, highest, highest_time_s, volume_m3 }: DraftView['curves'][number]) {
  const { range, peak, top } = t().draft.curve
  const river = answer === 'discharge_m3_s'
  const unit = river ? 'm³/s' : 'm'
  const values = lowest === highest ? [`${number(highest)} ${unit}`]
    : [`${range(number(lowest), number(highest))} ${unit}`, (river ? peak : top)(wholeDuration(highest_time_s))]
  return [...values, ...volume_m3 == null ? [] : [volume(volume_m3)]].join(', ')
}

/** One line for a step, or null while an answer is missing. */
export function summary({ answers, ground, openings, curves, missing }: DraftView, step: StepName) {
  if (!ground || missing.some(item => stepOf(item.answer) === step)) return null
  const { run, friction, water } = t().draft
  if (step === 'ground') {
    const [width, height, cell] = groundSize(ground)
    return run.ground(t().draft.result.metres(`${width} × ${height}`), cell, answers.bed?.kind === 'bathymetry')
  }
  if (step === 'friction') {
    return answers.friction?.kind === 'roughness' ? run.roughness(exact(answers.friction.manning_n), answers.friction.source) : friction.none
  }
  if (step === 'question') {
    return run.question(exactDuration(answers.duration_s!), exact(answers.depth_threshold_m!), answers.places!.length)
  }
  const [into, out] = ['river', 'outlet'].map(answer => {
    const open = openings.find(item => item.answer === answer)
    return open ? run.through(exact(open.width_m), open.edge) : ''
  }) as [string, string]
  const [flow = '', level] = ['discharge_m3_s', 'outflow'].map(answer => curves.filter(item => item.answer === answer).map(curveText)[0])
  return run.water(flow, into, level ? run.level(out, level) : out, answers.start?.kind === 'water' ? run.wet(exact(answers.start.level_m)) : water.dry)
}

/** What happened at a place, in one or two sentences. */
export function sentence(at: PlaceReading) {
  const { result } = t().draft
  const stopped = at.quality === 'complete' ? [] : [result.stopped(duration(at.elapsed_s))]
  if (at.max_depth_m == null || at.max_depth_time_s == null) return [result.dry, ...stopped].join(' ')
  const depth = at.max_depth_m < 0.01 ? result.film : result.metres(format(at.max_depth_m, { minimumFractionDigits: 2, maximumFractionDigits: 2 }))
  const highest = at.at_end_note ? result.most(depth, plain(at.at_end_note)) : result.highest(depth, duration(at.max_depth_time_s))
  const above = at.thresholds.map(({ depth_m, arrival_time_s: arrival, duration_s, open_at_end }) =>
    arrival == null ? result.never(exact(depth_m)) : (open_at_end ? result.open : result.above)(exact(depth_m), duration(duration_s)))
  return [highest, ...above, ...stopped].join(' ')
}
