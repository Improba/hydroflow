import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const prefix = '/api/v1/studio'
const runsApi = '/api/v1/runs'

async function readArchive(ctx, launch, expected, state, quality) {
  const { local, root, sha } = ctx
  const { run_id: id, resolved_study_sha256: digest } = launch
  const monitor = await (await local(`${runsApi}/${id}/monitor`)).json()
  assert.equal(monitor.state, state)
  assert.equal(monitor.quality, quality)
  const inspected = await (await local(`${runsApi}/${id}`)).json()
  const archive = await (await local(`${prefix}/runs/${id}`)).json()
  assert.equal(inspected.quality, quality)
  assert.deepEqual(inspected.manifest, archive.manifest)
  assert.equal(archive.manifest.run_id, id)
  assert.equal(archive.manifest.state, state)
  assert.equal(archive.manifest.resolved_study_sha256, digest)
  assert.deepEqual(archive.study, expected)
  assert.deepEqual(archive.manifest.terrain_metadata, expected.domain.terrain_metadata)
  const bytes = await readFile(join(root, id, 'study.resolved.json'))
  assert.deepEqual(JSON.parse(bytes), archive.study)
  assert.equal(sha(bytes), digest)

  const stream = await (await local(`${runsApi}/${id}/events`)).text()
  const events = stream.trim().split(/\r?\n\r?\n/).flatMap(block => {
    const name = block.match(/^event: (.+)$/m)?.[1]
    const data = block.match(/^data: (.+)$/m)?.[1]
    return name && data ? [{ name, ...JSON.parse(data) }] : []
  })
  assert.deepEqual(events.at(-1), { name: 'state', state, quality })
  const log = (await readFile(join(root, id, 'events.jsonl'), 'utf8')).trim()
  const archivedEvents = log ? log.split('\n').map(line => JSON.parse(line)) : []
  assert.deepEqual(events.slice(0, -1), archivedEvents.map(row => ({ name: row.warning ? 'warning' : 'progress', ...row })))
  return { id, digest, manifest: archive.manifest, frames: archive.frame_count, events }
}

async function prepareLaunch(ctx, expected, showLoading = false) {
  const { page, button, post, capture } = ctx
  await button('Check & run').click()
  let release
  const validatedRequest = '**' + prefix + '/validate'
  if (showLoading) {
    const gate = new Promise(resolve => { release = resolve })
    await page.route(validatedRequest, async route => {
      await gate
      await route.continue()
    }, { times: 1 })
  }
  const validated = post(prefix + '/validate', 200)
  const estimated = post(prefix + '/estimate', 200)
  try {
    await button('Validate and estimate').click()
    if (showLoading) await capture('validation-loading', page.getByText('Validating study inputs…', { exact: true }))
  } finally {
    release?.()
  }
  const [validation, estimate] = await Promise.all([validated, estimated])
  const digest = validation.reply.resolved_study_sha256
  assert.match(digest, /^[0-9a-f]{64}$/)
  assert.equal(estimate.reply.resolved_study_sha256, digest)
  assert.deepEqual(validation.request, estimate.request)
  assert.deepEqual(validation.request, expected)
  const { cells, frames, steps, runtime_s, peak_memory_bytes, output_bytes } = estimate.reply
  const panel = page.getByTestId('run-estimate')
  await panel.waitFor()
  await panel.getByText(/Actual runtime, peak worker memory and field storage can exceed these estimates/).waitFor()
  const field = label => panel.getByText(label, { exact: true })
  for (const [label, value] of [['Cells', cells], ['Stored frames', frames]]) {
    assert.match(await field(label).evaluate(node => node.parentElement.innerText),
      new RegExp('(?:^|\\s)' + value.toLocaleString('en-GB') + '(?:\\s|$)'))
  }
  for (const [label, range] of [
    ['Time steps', steps], ['Wall-clock runtime', runtime_s],
    ['Peak worker memory', peak_memory_bytes], ['Field storage', output_bytes],
  ]) {
    assert.ok(range.low > 0 && range.high >= range.low, label + ' has no ordered estimate')
    assert.ok((await field(label).evaluate(node => node.parentElement.innerText)).length > label.length)
  }
  await page.getByText(digest, { exact: true }).waitFor()
  assert.equal(cells, expected.domain.grid.columns * expected.domain.grid.rows)
  assert.equal(frames, 1 + expected.conditions.duration_s / expected.outputs.every_steps)
  assert.equal(estimate.reply.requested_threads, expected.numerics.threads)
  return estimate.reply
}

async function launchPrepared(ctx, study, digest) {
  const { button, post } = ctx
  const launched = post(prefix + '/launch', 202)
  await button('Start local run').click()
  const { request, reply, headers } = await launched
  assert.equal(headers['x-hydroflow-study-sha256'], digest)
  assert.equal(reply.resolved_study_sha256, digest)
  assert.deepEqual(request, study)
  return reply
}

async function waitForState(page, state, quality) {
  await page.locator(`[data-testid="run-monitor"][data-state="${state}"][data-quality="${quality}"]`).waitFor()
}

async function checkOfflineAndRejection(ctx, setSettings, study) {
  const { page, button, capture, post, offline, local } = ctx
  await setSettings({ name: 'a'.repeat(161) })
  await button('Check & run').click()
  const rejected = post(prefix + '/validate', 400)
  await button('Validate and estimate').click()
  assert.match((await rejected).reply.message, /at most 160 characters/)
  await page.getByText(/at most 160 characters/).waitFor()
  assert.ok(await button('Start local run').isDisabled())
  await capture('validation-rejected', page.getByText(/at most 160 characters/))

  await setSettings({ name: study.name })
  await button('Check & run').click()
  offline.validation = true
  const outage = page.waitForEvent('requestfailed', {
    predicate: req => new URL(req.url()).pathname === prefix + '/validate',
  })
  await button('Validate and estimate').click()
  await outage
  await page.getByText(/check that the local HydroFlow server is running/i).waitFor()
  assert.ok(await button('Start local run').isDisabled())
  await capture('validation-offline', page.getByText(/check that the local HydroFlow server is running/i))
  offline.validation = false

  const response = await local(runsApi + '/list', {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}',
  })
  return (await response.json()).runs.map(row => row.run_id).sort()
}

export async function runPreparation(ctx, setSettings, study, initialDepth) {
  const { page, button, capture, local, post, sha } = ctx
  const initialRuns = await checkOfflineAndRejection(ctx, setSettings, study)
  const estimate = await prepareLaunch(ctx, study, true)
  const afterEstimate = await local(runsApi + '/list', {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}',
  })
  assert.deepEqual((await afterEstimate.json()).runs.map(row => row.run_id).sort(), initialRuns)
  await capture('run-estimate', page.getByTestId('run-estimate').getByText('Wall-clock runtime', { exact: true }))
  await page.getByText('Basemap off', { exact: true }).waitFor()
  await capture('validation-offline-local-success', page.getByText('Input checks passed', { exact: true }))

  const completed = await launchPrepared(ctx, study, estimate.resolved_study_sha256)
  await waitForState(page, 'completed', 'complete')
  const completeArchive = await readArchive(ctx, completed, study, 'completed', 'complete')
  assert.equal(completeArchive.frames, estimate.frames)
  assert.equal(completeArchive.manifest.diagnostics.elapsed_s, study.conditions.duration_s)
  assert.equal(completeArchive.manifest.resources.cpu_threads, study.numerics.threads)
  const finalProgress = completeArchive.events.filter(row => row.name === 'progress').at(-1)
  assert.equal(finalProgress.elapsed_s, study.conditions.duration_s)
  const field = await local(`${prefix}/runs/${completeArchive.id}/frames/0/depth`)
  const bytes = Buffer.from(await field.arrayBuffer())
  assert.equal(field.headers.get('etag'), '"' + sha(bytes) + '"')
  assert.equal(bytes.length, estimate.cells * 8)
  for (let i = 0; i < bytes.length; i += 8) assert.equal(bytes.readDoubleLE(i), initialDepth)
  await capture('run-completed', page.getByTestId('run-results'))

  const long = structuredClone(study)
  long.conditions.duration_s = 100000
  long.outputs.every_steps = 50
  await setSettings({ duration: long.conditions.duration_s, period: long.outputs.every_steps })
  const longEstimate = await prepareLaunch(ctx, long)
  const running = await launchPrepared(ctx, long, longEstimate.resolved_study_sha256)
  const path = runsApi + '/' + running.run_id
  await waitForState(page, 'running', 'pending')
  const progress = page.locator('[data-testid="run-progress"][value]')
  await page.waitForFunction(() => Number(document.querySelector('[data-testid="run-progress"]')?.value) > 0)
  const seenElapsed = Number(await progress.getAttribute('value'))
  assert.equal(Number(await progress.getAttribute('max')), long.conditions.duration_s)
  assert.ok(seenElapsed >= long.outputs.every_steps && seenElapsed < long.conditions.duration_s)
  await capture('run-monitoring', progress)
  const cancelling = post(path + '/cancel', 202)
  await button('Cancel run').click()
  assert.equal((await cancelling).reply.cancellation_requested, true)
  await waitForState(page, 'cancelled', 'partial')
  const cancelledArchive = await readArchive(ctx, running, long, 'cancelled', 'partial')
  assert.ok(cancelledArchive.frames >= 2 && cancelledArchive.frames < longEstimate.frames)
  assert.ok(cancelledArchive.events.some(event => event.name === 'progress' && event.elapsed_s === seenElapsed))
  await capture('run-cancelled', page.getByTestId('run-results'))

  await setSettings({ duration: study.conditions.duration_s, period: study.outputs.every_steps })
  await button('Flow conditions').click()
  const east = page.locator('#conditions-edge-east')
  if (await east.getAttribute('aria-expanded') === 'false') await east.click()
  await page.locator('#conditions-east-type').selectOption('level')
  await page.locator('#conditions-east-stage-value').fill('1')
  await page.getByText('Tangential velocity', { exact: true }).click()
  await page.locator('#conditions-east-tangent-value').fill('0.1')
  await button('Apply boundary').click()
  const invalidPhysics = structuredClone(study)
  invalidPhysics.conditions.boundaries.find(side => side.edge === 'east').condition = {
    kind: 'hydraulic', value: { level: { stage_m: { constant: 1 }, tangent_m_s: { constant: 0.1 } } },
  }
  const invalidEstimate = await prepareLaunch(ctx, invalidPhysics)
  const failed = await launchPrepared(ctx, invalidPhysics, invalidEstimate.resolved_study_sha256)
  await waitForState(page, 'failed', 'failed')
  const failedArchive = await readArchive(ctx, failed, invalidPhysics, 'failed', 'failed')
  const warnings = failedArchive.manifest.warnings.join(' ')
  assert.match(warnings, /requires active depth/)
  assert.equal(failedArchive.frames, 1)
  await capture('run-failed', page.getByTestId('run-results'))

  const nav = page.getByRole('navigation', { name: 'Studio navigation' })
  const discard = page.getByRole('dialog', { name: 'Discard unsaved changes?', exact: true })
  const keepEditing = discard.getByRole('button', { name: 'Keep editing', exact: true })
  const discardChanges = discard.getByRole('button', { name: 'Discard changes', exact: true })
  const focused = page.locator(':focus')
  async function leaveDraft(link) {
    const trigger = nav.getByRole('link', { name: link, exact: true })
    const destination = await trigger.getAttribute('href')
    const source = page.url()
    await trigger.click()
    await keepEditing.and(focused).waitFor()
    if (link === 'Studies') await capture('discard-draft', discard)
    await page.keyboard.press('Enter')
    await discard.waitFor({ state: 'hidden' })
    await trigger.and(focused).waitFor()
    assert.equal(page.url(), source)
    await page.getByText('Unsaved changes', { exact: true }).waitFor()
    await page.getByTestId('run-results').waitFor()
    await trigger.click()
    assert.equal(page.url(), source)
    await discardChanges.click()
    await page.waitForURL(new URL(destination, source).href)
  }
  await leaveDraft('Studies')
  const lakePath = prefix + '/examples/lake-at-rest'
  const lake = await (await local(lakePath)).json()
  lake.conditions.duration_s = 1000000
  lake.outputs.every_steps = lake.conditions.duration_s
  await page.locator('a[href="#/example/lake-at-rest"]').click()
  await button('Prepare study').click()
  const draftName = 'Lake at rest draft for discard check'
  const draftHeading = page.getByRole('heading', { name: draftName, exact: true })
  const back = button('Back to original')
  await setSettings({ name: draftName })
  await draftHeading.waitFor()
  await back.click()
  await keepEditing.and(focused).waitFor()
  await page.keyboard.press('Escape')
  await discard.waitFor({ state: 'hidden' })
  await back.and(focused).waitFor()
  await draftHeading.waitFor()
  await back.click()
  await discardChanges.click()
  await draftHeading.waitFor({ state: 'hidden' })
  await page.getByRole('heading', { name: lake.name, exact: true }).waitFor()
  await button('Prepare study').click()
  await setSettings({ duration: lake.conditions.duration_s, period: lake.outputs.every_steps })
  const budget = await prepareLaunch(ctx, lake)
  assert.ok(budget.reference_exceeds_step_budget)
  const capped = await launchPrepared(ctx, lake, budget.resolved_study_sha256)
  await waitForState(page, 'failed', 'unconverged')
  const cappedArchive = await readArchive(ctx, capped, lake, 'failed', 'unconverged')
  assert.equal(cappedArchive.manifest.diagnostics.step_count, 100000)
  assert.ok(cappedArchive.frames < budget.frames)
  await capture('run-unconverged', page.getByTestId('run-results'))

  await leaveDraft('Run history')
  await page.getByRole('link', { name: cappedArchive.id, exact: true }).click()
  const notice = page.getByTestId('reading-quality')
  await notice.filter({ hasText: 'solver reached its step limit' }).waitFor()
  assert.match(await notice.innerText(), /100[ ,]?000 steps/)
  await capture('run-step-limit')
  await page.getByRole('link', { name: 'Local run history', exact: true }).click()
  const cancelledLink = page.getByRole('link', { name: cancelledArchive.id, exact: true })
  await cancelledLink.waitFor()
  await page.getByRole('row').filter({ has: cancelledLink }).getByText('Partial results', { exact: true }).waitFor()
  const completedLink = page.getByRole('link', { name: completeArchive.id, exact: true })
  await completedLink.waitFor()
  await capture('run-history')
  await completedLink.click()
  await page.getByRole('slider', { name: 'Saved time' }).waitFor()
  const declaration = page.getByRole('region', { name: 'Riverbed declaration', exact: true })
  const metadata = completeArchive.manifest.terrain_metadata
  await declaration.getByRole('heading', { name: 'Bed elevation source', exact: true }).waitFor()
  await declaration.getByText('Assumed bed', { exact: true }).waitFor()
  await declaration.getByText(metadata.bed.description, { exact: true }).waitFor()
  await capture('run-results')
  const terrain = button('Terrain & bed')
  await terrain.click()
  assert.equal(await terrain.getAttribute('aria-current'), 'true')
  const sources = declaration.getByRole('region', { name: 'Source provenance', exact: true })
  const original = metadata.provenance[0]
  await sources.getByText(original.source, { exact: true }).waitFor()
  await sources.getByText('Source evidence', { exact: true }).click()
  const inputDigest = sources.getByText('Input SHA-256', { exact: true }).locator('xpath=following-sibling::dd[1]')
  await inputDigest.waitFor()
  assert.equal(await inputDigest.innerText(), original.input_sha256)
  await sources.getByText(/Clipped to the requested extent/).waitFor()
  await capture('run-provenance')

  return {
    estimate,
    completed: {
      id: completeArchive.id, digest: completeArchive.digest, frames: completeArchive.frames,
      finalProgress, initialDepthSha256: sha(bytes),
    },
    cancelled: {
      id: cancelledArchive.id, digest: cancelledArchive.digest, frames: cancelledArchive.frames,
      seenElapsed, event: cancelledArchive.events.at(-1),
    },
    failed: { id: failedArchive.id, digest: failedArchive.digest, frames: failedArchive.frames, warnings },
    unconverged: {
      id: cappedArchive.id, digest: cappedArchive.digest, frames: cappedArchive.frames,
      steps: cappedArchive.manifest.diagnostics.step_count,
    },
  }
}
