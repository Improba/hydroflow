import assert from 'node:assert/strict'
import { checkPeakFields, exportRun, post, runPath } from './read-export.mjs'

export const probe = 'Inside probe'
export const section = 'Valley cross-section'
export const sectionColumn = 7
export const sectionFirstRow = 2
export const sectionLastRow = 9
export const assumedBed = 'The fictional valley elevations are used as the model bed.'

function observations(example) {
  const study = structuredClone(example)
  const { grid, projected_crs } = study.domain
  const point = (column, row) => ({
    easting_m: grid.origin_easting_m + column * grid.cell_width_m,
    northing_m: grid.origin_northing_m - row * grid.cell_height_m,
  })
  study.name = 'Saved readings with a registered mask'
  study.domain.terrain_metadata = { bed: { kind: 'assumption', description: assumedBed } }
  study.domain.probes = [
    { id: probe, point: point(6.5, 5.5) },
    { id: 'Mask boundary probe', point: point(7, 5.5) },
    { id: 'Outside mask probe', point: point(8.5, 5.5) },
  ]
  study.domain.sections = [{
    id: section,
    start: point(sectionColumn + 0.5, sectionFirstRow + 0.5),
    end: point(sectionColumn + 0.5, sectionLastRow + 0.5),
  }]
  study.domain.exclusion_mask = {
    registration: { kind: 'registered', projected_crs, grid },
    provenance: { source: 'Local test raster', description: 'One excluded cell on the synthetic grid' },
    excluded: example.conditions.initial.depth_m.map((_, i) => i === 5 * grid.columns + 6),
  }
  return study
}

async function postRun(local, study) {
  const { run_id: id } = await (await post(local, '/api/v1/runs', study)).json()
  await (await local('/api/v1/runs/' + id + '/events')).text()
  return id
}

async function evaluateFixture(local, evidence, label, id, state, quality) {
  const archive = await (await local(runPath(id))).json()
  const study = archive.study
  assert.equal(archive.manifest.run_id, id)
  assert.equal(archive.manifest.state, state)
  assert.equal(archive.quality, quality)
  const [fields, series] = await Promise.all(['fields', 'series'].map(kind => exportRun(local, evidence, label, id, kind)))
  for (const { artifact } of [fields, series]) {
    assert.equal(artifact.quality, quality)
    assert.equal(artifact.state, state)
  }
  const { metadata, attributes } = fields.data
  assert.equal(metadata.run_id, id)
  assert.equal(metadata.state, state)
  assert.equal(metadata.quality, quality)
  assert.equal(metadata.resolved_study_sha256, archive.manifest.resolved_study_sha256)
  assert.equal(attributes.time.start_time_utc, study.conditions.start_time_utc)
  assert.deepEqual(attributes.grid, study.domain.grid)
  const [first] = series.data
  assert.equal(first.source, 'run')
  assert.equal(first.run_id, id)
  assert.equal(first.result_quality, quality)
  assert.equal(first.run_state, state)
  assert.equal(Number(first.stored_frames), metadata.stored_frames)
  assert.equal(Number(first.scheduled_frames), metadata.scheduled_frames)
  assert.equal(first.start_time_utc, attributes.time.start_time_utc)
  assert.ok(metadata.stored_frames > 0)
  if (quality === 'complete') assert.equal(metadata.stored_frames, metadata.scheduled_frames)
  else assert.ok(metadata.stored_frames < metadata.scheduled_frames)
  const fixture = { id, archive, fields, series, study }
  return { ...fixture, peaks: await checkPeakFields(local, fixture) }
}

export async function makeFixtures({ local, evidence, id, study }) {
  const registered = observations(study)
  const missing = structuredClone(registered)
  missing.name = 'Missing readings with uncertain mask registration'
  missing.domain.exclusion_mask.registration = { kind: 'unverified', reason: 'Location of source raster uncertain' }
  missing.outputs.fields = missing.outputs.fields.filter(field => field.name === 'velocity_east')

  const partial = structuredClone(registered)
  partial.name = 'Interrupted saved readings'
  partial.conditions.duration_s = 4000
  partial.outputs.every_steps = 40
  partial.numerics.max_runtime_ms = 1

  return {
    baseline: await evaluateFixture(local, evidence, 'baseline', id, 'completed', 'complete'),
    registered: await evaluateFixture(local, evidence, 'registered', await postRun(local, registered), 'completed', 'complete'),
    missing: await evaluateFixture(local, evidence, 'missing', await postRun(local, missing), 'completed', 'complete'),
    partial: await evaluateFixture(local, evidence, 'partial', await postRun(local, partial), 'interrupted', 'partial'),
  }
}
