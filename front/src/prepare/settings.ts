import type { Study } from '../studio/api.ts'

export const fields = {
  depth: 'Depth',
  velocity_east: 'East velocity',
  velocity_north: 'North velocity',
} as const
export type WaterField = keyof typeof fields
export const fieldNames = Object.keys(fields) as WaterField[]

export const reasons = {
  name: 'Keep the source name for traceability or name this version before saving.',
  start: 'UTC aligns all boundary signals and recorded outputs to a common clock.',
  duration: 'The source window sets the end of the calculation. Check that the event fits inside it.',
  interval: 'Each saved frame costs storage. A shorter interval can capture a sharper peak.',
  threads: 'The source allocation keeps repeat runs comparable. More workers can help on larger grids.',
  limit: 'Leave blank to integrate to the end without a time limit. A deadline can produce a partial run.',
  gravity: 'The source value sets gravitational acceleration. 9.81 m/s² approximates surface gravity on Earth.',
  cfl: 'A fraction below one limits travel per time step. A smaller value requires more steps.',
  dry: 'The solver treats very shallow cells as dry to avoid unstable velocities.',
  depth: 'Depth identifies wet cells and supports water-level readings.',
  velocity_east: 'East velocity is needed with north velocity to calculate speed.',
  velocity_north: 'North velocity completes the horizontal vector used to compute flow across a section.',
}

export function toSettings(study: Study) {
  const n = study.numerics
  if (!('gravity' in n)) throw new Error('A hydraulic study is required.')
  return {
    name: study.name, start: study.conditions.start_time_utc,
    duration: String(study.conditions.duration_s), interval: String(study.outputs.every_steps),
    threads: String(n.threads), limit: String(n.max_runtime_ms ?? ''),
    cfl: String(n.cfl), gravity: String(n.gravity), dry: String(n.dry_depth),
    saved: fieldNames.filter(name => study.outputs.fields.some(field => field.name === name)),
  }
}

export type Settings = ReturnType<typeof toSettings>

function positive(text: string, label: string, integer = true) {
  const value = Number(text)
  if (!Number.isFinite(value) || value <= 0 || (integer && !Number.isSafeInteger(value))) {
    throw new Error(`${label} must be a positive ${integer ? 'whole ' : ''}number.`)
  }
  return value
}

export function fromSettings(study: Study, input: Settings): Study {
  if (!('gravity' in study.numerics)) throw new Error('A hydraulic study is required.')
  const name = input.name
  if (!name.trim()) throw new Error('Give the study a name.')
  const start = new Date(input.start)
  if (!Number.isFinite(start.getTime()) || (start.toISOString() !== input.start
    && start.toISOString().replace('.000Z', 'Z') !== input.start)) {
    throw new Error('Use a valid UTC start, for example 2026-01-01T00:00:00.000Z.')
  }
  const duration = positive(input.duration, 'Duration')
  const interval = positive(input.interval, 'Save interval')
  if (duration % interval) throw new Error('Choose a save interval that divides the duration exactly.')
  const threads = positive(input.threads, 'Worker count')
  if (threads > 64) throw new Error('Select at most 64 worker threads.')
  const cfl = positive(input.cfl, 'Courant number', false)
  if (cfl >= 1) throw new Error('The Courant number must be below one.')
  const numerics = { ...study.numerics, threads, cfl,
    gravity: positive(input.gravity, 'Gravity', false), dry_depth: positive(input.dry, 'Dry depth', false) }
  if (input.limit.trim()) numerics.max_runtime_ms = positive(input.limit, 'Time limit')
  else delete numerics.max_runtime_ms

  if (!input.saved.length) throw new Error('Choose at least one field to save.')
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
