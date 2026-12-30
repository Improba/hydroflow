import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { gunzipSync } from 'node:zlib'
import { post, runPath, sha } from './read-export.mjs'

const studies = '/api/v1/studio/studies'
export const variantName = 'Variant B: redistributed initial water'
export const probes = {
  clear: { id: 'Western clear probe', column: 3, row: 5 },
  negative: { id: 'Eastern clear probe', column: 4, row: 5 },
  excluded: { id: 'Excluded probe', column: 6, row: 5 },
  edge: { id: 'Exclusion edge probe', column: 6, row: 5, edge: true },
}

export const button = (page, name) => page.getByRole('button', { name, exact: true })
export const cli = (target, root, ...args) =>
  JSON.parse(execFileSync(join(target, 'hydroflow'), ['--root', root, ...args], { encoding: 'utf8' }))

export function postResponse(page, path) {
  return page.waitForResponse(response => response.request().method() === 'POST' &&
    new URL(response.url()).pathname === path)
}

export async function selectRuns(page, left, right) {
  await page.getByLabel('Run A', { exact: true }).selectOption(left.id)
  await page.getByLabel('Run B', { exact: true }).selectOption(right.id)
}

export async function openComparison(page, left, right) {
  await selectRuns(page, left, right)
  const compared = postResponse(page, '/api/v1/compare')
  await button(page, 'Compare runs').click()
  const response = await compared
  assert.deepEqual(response.request().postDataJSON(), { left_run_id: left.id, right_run_id: right.id })
  return response
}

function baseline(example) {
  const study = structuredClone(example)
  study.name = 'Variant A: fictional valley baseline'
  study.conditions.duration_s = 8
  const { grid, projected_crs } = study.domain
  study.domain.terrain_metadata = {
    bed: { kind: 'assumption', description: 'The fictional valley elevations are the model bed.' },
  }
  study.domain.probes = Object.values(probes).map(({ id, column, row, edge }) => ({
    id, point: {
      easting_m: grid.origin_easting_m + (column + (edge ? 0 : 0.5)) * grid.cell_width_m,
      northing_m: grid.origin_northing_m - (row + 0.5) * grid.cell_height_m,
    },
  }))
  study.domain.exclusion_mask = {
    registration: { kind: 'registered', projected_crs, grid },
    provenance: { source: 'Fictional comparison fixture', description: 'One excluded cell on the grid' },
    excluded: study.conditions.initial.depth_m.map((_, i) => i === probes.excluded.row * grid.columns + probes.excluded.column),
  }
  return study
}

function variantOf(study) {
  const variant = structuredClone(study)
  variant.name = variantName
  const { columns } = study.domain.grid
  variant.conditions.initial.depth_m = study.conditions.initial.depth_m.map((depth, i) => {
    const row = Math.floor(i / columns)
    const col = i % columns
    if (row >= 4 && row <= 7 && col >= 2 && col <= 5) return Number((depth + (col < 4 ? 0.25 : -0.25)).toFixed(3))
    return depth
  })
  return variant
}

export async function archive(env, id, quality) {
  const { local, root } = env
  await (await local('/api/v1/runs/' + id + '/events')).text()
  const record = await (await local(runPath(id))).json()
  const path = join(root, id)
  const manifest = JSON.parse(await readFile(join(path, 'manifest.json')))
  const studyBytes = await readFile(join(path, 'study.resolved.json'))
  assert.equal(record.quality, quality)
  assert.equal(manifest.run_id, id)
  assert.deepEqual(manifest, record.manifest)
  assert.equal(sha(studyBytes), manifest.resolved_study_sha256)
  assert.deepEqual(JSON.parse(studyBytes), record.study)
  return { id, path, ...record }
}

export async function launch(env, study, quality) {
  const { run_id: id } = await (await post(env.local, '/api/v1/runs', study)).json()
  return archive(env, id, quality)
}

export async function makeComparisonFixtures(env) {
  const study = baseline(env.study)
  const saved = await (await post(env.local, studies, study)).json()
  assert.deepEqual(saved.study, study)
  const savedPath = join(env.root, '.studio-studies', saved.id + '.json')
  const original = await readFile(savedPath)
  assert.deepEqual(JSON.parse(original), study)
  assert.equal(saved.id, saved.resolved_study_sha256)
  const left = await launch(env, study, 'complete')
  assert.deepEqual(left.study, study)
  const unverified = structuredClone(study)
  unverified.name = 'Variant with no mask'
  delete unverified.domain.exclusion_mask
  const unknown = await launch(env, unverified, 'complete')
  const interrupted = structuredClone(study)
  interrupted.name = 'Variant interrupted before completion'
  interrupted.conditions.duration_s = 4000
  interrupted.outputs.every_steps = 40
  interrupted.numerics.max_runtime_ms = 1
  const partial = await launch(env, interrupted, 'partial')
  assert.equal(partial.manifest.state, 'interrupted')
  assert.ok(partial.frame_count > 0 && partial.frame_count < 1 + 4000 / interrupted.outputs.every_steps)
  return { saved, savedPath, original, left, expected: variantOf(study), unknown, partial }
}

export async function copyAndRun(env, page, capture, fixtures) {
  const { saved, savedPath, original, expected } = fixtures
  const copied = { ...saved.study, name: expected.name }
  await page.goto(env.base + '/#/study/' + saved.id)
  await page.getByRole('heading', { name: saved.study.name, exact: true }).waitFor()
  await page.locator('.studio-map[data-painted="true"]').waitFor()
  await capture('original-study')
  await button(page, 'Copy as variant').click()
  const dialog = page.getByRole('dialog', { name: 'Copy as variant', exact: true })
  await dialog.getByRole('textbox', { name: 'Variant name' }).fill(expected.name)
  await capture('copy-dialog')
  await dialog.getByRole('button', { name: 'Create variant' }).click()
  await page.getByRole('heading', { name: copied.name, exact: true }).waitFor()
  const copiedId = /#\/study\/([a-f0-9]{64})$/.exec(page.url())?.[1]
  assert.ok(copiedId && copiedId !== saved.id)
  const copy = await (await env.local(studies + '/' + copiedId)).json()
  assert.deepEqual(copy.study, copied)
  await capture('copied-study')

  await button(page, 'Prepare study').click()
  await button(page, 'Flow conditions').click()
  await button(page, 'Edit initial depth grid').click()
  const { columns, rows } = expected.domain.grid
  const values = expected.conditions.initial.depth_m
  const grid = Array.from({ length: rows }, (_, row) => values.slice(row * columns, (row + 1) * columns).join(' '))
  await page.getByLabel('Initial depth grid (m)', { exact: true }).fill(grid.join('\n'))
  await capture('variant-edit')
  await button(page, 'Apply initial water').click()
  await button(page, 'Save as new study').click()
  const savedVariant = page.getByRole('link', { name: 'Saved locally' })
  await savedVariant.waitFor()
  const variantId = (await savedVariant.getAttribute('href')).split('/').at(-1)
  assert.notEqual(variantId, copiedId)
  assert.deepEqual((await (await env.local(studies + '/' + variantId)).json()).study, expected)
  await button(page, 'Check & run').click()
  await button(page, 'Validate and estimate').click()
  await page.getByText('Input checks passed', { exact: true }).waitFor()
  const launched = postResponse(page, '/api/v1/studio/launch')
  await button(page, 'Start local run').click()
  const response = await launched
  assert.equal(response.status(), 202)
  const { run_id: id, resolved_study_sha256: digest } = await response.json()
  assert.deepEqual(response.request().postDataJSON(), expected)
  assert.equal(digest, variantId)
  const right = await archive(env, id, 'complete')
  await page.locator('[data-testid="run-monitor"][data-quality="complete"]').waitFor()
  await capture('variant-complete')
  assert.deepEqual(right.study, expected)
  assert.equal(right.manifest.resolved_study_sha256, variantId)
  assert.deepEqual(await readFile(savedPath), original)
  assert.deepEqual((await (await env.local(studies + '/' + copiedId)).json()).study, copied)
  return { right, copiedId, variantId }
}

export async function archivedField(fixture, name, index) {
  const path = `fields/${name}/c/${index}/0/0`
  const entry = fixture.manifest.artefacts.find(artifact => artifact.path === path)
  assert.ok(entry)
  const compressed = await readFile(join(fixture.path, path))
  assert.equal(compressed.length, entry.size_bytes)
  assert.equal(sha(compressed), entry.sha256)
  const meta = JSON.parse(await readFile(join(fixture.path, 'fields', name, 'zarr.json')))
  const raw = gunzipSync(compressed)
  const { rows, columns } = fixture.study.domain.grid
  assert.deepEqual(meta.shape, [fixture.frame_count, rows, columns])
  assert.equal(meta.data_type, 'float64')
  assert.equal(raw.length, rows * columns * 8)
  const samples = Array.from({ length: rows * columns }, (_, i) => raw.readDoubleLE(i * 8))
  return { sha256: sha(raw), samples }
}
