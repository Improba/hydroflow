import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { en } from './lang/en/index.ts'
import type { Study } from './studio/api.ts'
import { fieldNames, fromSettings, toSettings } from './prepare/settings.ts'
import type { Settings } from './prepare/settings.ts'

function example(): Study {
  const file = new URL('../../crates/hydroflow-model/examples/hydraulic.json', import.meta.url)
  return JSON.parse(readFileSync(file, 'utf8')) as Study
}

test('editable run settings preserve all unspecified inputs and explain each prefilled value', () => {
  const study = example()
  const original = JSON.stringify(study)
  const initial = toSettings(study)
  assert.deepEqual(fromSettings(study, initial), study)
  assert.deepEqual(Object.keys(en.prepare.settings.reasons).sort(),
    [...Object.keys(initial).filter(key => key !== 'saved'), ...fieldNames].sort())
  for (const reason of Object.values(en.prepare.settings.reasons)) assert.ok(reason.trim().length > 20)
  const edited = fromSettings(study, { ...initial, threads: '4', interval: '1', limit: '1000', saved: ['depth'] })
  assert.equal(edited.outputs.fields.length, 1)
  assert.equal(edited.outputs.fields[0]?.name, 'depth')
  assert.deepEqual(edited.domain, study.domain)
  assert.deepEqual(edited.conditions, study.conditions)
  assert.deepEqual(edited.numerics, { ...study.numerics, threads: 4, max_runtime_ms: 1000 })
  assert.deepEqual(fromSettings(edited, initial), study)
  assert.equal(JSON.stringify(study), original)
})

test('incomplete or inconsistent run settings cannot be applied', () => {
  const study = example()
  const initial = toSettings(study)
  const cases: Partial<Settings>[] = [
    { name: ' ' }, { start: '2025-02-29T00:00:00.000Z' }, { duration: '5' }, { duration: '3.2' },
    { interval: '0' }, { threads: '65' }, { threads: '' }, { limit: '-1' }, { saved: [] },
    { gravity: 'Infinity' }, { cfl: '1' }, { cfl: '0' }, { dry: '-0.1' },
  ]
  for (const fields of cases) assert.throws(() => fromSettings(study, { ...initial, ...fields }))
})

test('editing resources keeps an accepted whole-second UTC timestamp', () => {
  const study = example()
  study.conditions.start_time_utc = '2026-01-01T00:00:00Z'
  const edited = fromSettings(study, { ...toSettings(study), threads: '4' })
  assert.deepEqual(edited.conditions, study.conditions)
})
