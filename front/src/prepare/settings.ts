import { message } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import type { Study } from '../studio/api.ts'
import { readDecimal } from '../studio/grid.ts'

export const fieldNames = ['depth', 'velocity_east', 'velocity_north'] as const
export type WaterField = typeof fieldNames[number]
type Errors = Texts['prepare']['settings']['errors']
const failure = (pick: (errors: Errors) => string) => new Error(message(texts => pick(texts.prepare.settings.errors)))

export function toSettings(study: Study) {
  const n = study.numerics
  if (!('gravity' in n)) throw failure(errors => errors.hydraulic)
  return {
    name: study.name, start: study.conditions.start_time_utc,
    duration: String(study.conditions.duration_s), interval: String(study.outputs.every_steps),
    threads: String(n.threads), limit: String(n.max_runtime_ms ?? ''),
    cfl: String(n.cfl), gravity: String(n.gravity), dry: String(n.dry_depth),
    saved: fieldNames.filter(name => study.outputs.fields.some(field => field.name === name)),
  }
}

export type Settings = ReturnType<typeof toSettings>

function positive(text: string, label: keyof Errors['labels'], integer = true) {
  const value = readDecimal(text)
  if (!Number.isFinite(value) || value <= 0 || (integer && !Number.isSafeInteger(value))) {
    throw failure(errors => errors.positive(errors.labels[label], integer))
  }
  return value
}

export function fromSettings(study: Study, input: Settings): Study {
  if (!('gravity' in study.numerics)) throw failure(errors => errors.hydraulic)
  const name = input.name
  if (!name.trim()) throw failure(errors => errors.name)
  const start = new Date(input.start)
  if (!Number.isFinite(start.getTime()) || (start.toISOString() !== input.start
    && start.toISOString().replace('.000Z', 'Z') !== input.start)) {
    throw failure(errors => errors.start)
  }
  const duration = positive(input.duration, 'duration')
  const interval = positive(input.interval, 'interval')
  if (duration % interval) throw failure(errors => errors.divides)
  const threads = positive(input.threads, 'threads')
  if (threads > 64) throw failure(errors => errors.threads)
  const cfl = positive(input.cfl, 'cfl', false)
  if (cfl >= 1) throw failure(errors => errors.cfl)
  const numerics = { ...study.numerics, threads, cfl,
    gravity: positive(input.gravity, 'gravity', false), dry_depth: positive(input.dry, 'dry', false) }
  if (input.limit.trim()) numerics.max_runtime_ms = positive(input.limit, 'limit')
  else delete numerics.max_runtime_ms

  if (!input.saved.length) throw failure(errors => errors.fields)
  const kept = study.outputs.fields.filter(field => input.saved.some(name => name === field.name))
  for (const field of input.saved) {
    if (!kept.some(existing => existing.name === field)) kept.push({
      name: field, unit: field === 'depth' ? 'm' : 'm/s',
      dimensions: { kind: 'horizontal_grid', vertical: { kind: 'depth_average' } },
    })
  }
  return {
    ...study, name, numerics, conditions: { ...study.conditions, start_time_utc: input.start, duration_s: duration },
    outputs: { ...study.outputs, every_steps: interval, fields: kept },
  }
}
