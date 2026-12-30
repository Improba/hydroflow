import { appendFile, mkdir, writeFile } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'
import { openBrowser, viewport } from './browser.mjs'
import { assignment } from './catalog.mjs'
import { notesFields, parseStep } from './session.mjs'

export async function saveJson(path, data) {
  await writeFile(path, JSON.stringify(data, null, 2) + '\n', { mode: 0o600 })
}

export function emptyAttempt(row) {
  return {
    version: 1, ...row, status: 'unexecuted', elapsed_seconds: 0, actions: 0, gestures: [], answers: [],
    notes: Object.fromEntries(notesFields.map(field => [field, []])),
    console_errors: 0, failed_requests: 0, difficulty: false,
  }
}

function capture(browser, directory, name) {
  return browser.screenshot().then(async data => {
    const path = join(directory, 'screenshots', name + '.png')
    await writeFile(path, Buffer.from(data, 'base64'), { mode: 0o600 })
    return data
  })
}

async function actionLog(directory, data) {
  const line = { at: new Date().toISOString(), ...data }
  await appendFile(join(directory, 'actions.jsonl'), JSON.stringify(line) + '\n')
}

export async function conduct({ row, catalog, channel, adapter, fixture, directory, signal, identity }) {
  const attempt = emptyAttempt(row)
  const mission = catalog.missions[row.mission_id]
  const versions = { ...identity, ...row.tester, browser: null, renderer: null }
  let application
  let browser
  let state = {}
  let started
  let stepSignal
  let infrastructureFailure = false
  const finish = (status, error, ended = performance.now()) => {
    attempt.status = status
    if (started !== undefined) attempt.elapsed_seconds = (ended - started) / 1000
    if (error) attempt.error = String(error.message ?? error)
  }
  await mkdir(join(directory, 'screenshots'), { mode: 0o700 })
  await Promise.all(['actions', 'console', 'network'].map(name =>
    writeFile(join(directory, name + '.jsonl'), '', { mode: 0o600 })))
  try {
    Object.assign(versions, await channel.prepare(row, signal))
    try {
      application = await adapter.prepare({ row, mission, fixture, directory, signal })
      if (typeof application.close !== 'function' || typeof application.capture !== 'function') {
        throw new Error('Application adapter must provide capture and close operations')
      }
    } catch (error) {
      infrastructureFailure = true
      throw error
    }
    const files = new Map(Object.entries(application.files ?? {}))
    if ([...files].some(([name, path]) => !name || typeof path !== 'string' || !isAbsolute(path))) {
      throw new Error('Application file chooser entries must use trusted absolute paths')
    }
    browser = await openBrowser(application.url, directory)
    Object.assign(versions, browser.versions)
    await browser.navigate()
    async function frame(name) {
      let image
      const snapshot = async () => { image = await browser.screenshot(); return image }
      await application.observe?.({ browser, frame: name, snapshot })
      if (image === undefined) return capture(browser, directory, name)
      await writeFile(join(directory, 'screenshots', name + '.png'), Buffer.from(image, 'base64'), { mode: 0o600 })
      return image
    }
    let screenshot = await frame('start')
    const brief = assignment(catalog, mission)
    started = performance.now()
    const timeLimit = mission.budget.seconds * 1000
    const actionLimit = mission.budget.actions
    const difficulty = catalog.protocol.observations.action_ratio * mission.reference_path.length
    const timeSignal = AbortSignal.timeout(timeLimit)
    stepSignal = AbortSignal.any([signal, timeSignal])
    const clockExpired = () => performance.now() - started >= timeLimit || timeSignal.aborted
    const show = (type, sequence) => ({
      type, id: row.id, sequence, png: screenshot,
      ...(browser.chooser() && { files: [...files.keys()] }),
      ...(type === 'start' && { assignment: brief }),
    })
    await channel.send(show('start', 0), stepSignal)
    let sequence = 0

    while (true) {
      if (clockExpired()) {
        finish('budget_exhausted')
        attempt.exhausted = 'time'
        break
      }
      const message = await channel.read(stepSignal)
      const received = performance.now()
      if (received - started >= timeLimit) continue
      if (message.id !== row.id || message.sequence !== sequence) continue
      const step = parseStep(message, viewport, files, browser.chooser())
      for (const [field, notes] of Object.entries(step.notes ?? {})) {
        attempt.notes[field].push(...notes)
      }
      if (step.type === 'submit' || step.type === 'abandon') {
        attempt.answers = step.answers ?? []
        finish(step.type === 'submit' ? 'submitted' : 'tester_abandoned', undefined, received)
        await actionLog(directory, {
          kind: step.type, notes: step.notes, elapsed_seconds: attempt.elapsed_seconds,
        })
        break
      }
      if (step.type === 'gesture') {
        const { action, intent, screen, target } = step
        const dispatchedAt = performance.now()
        if (dispatchedAt - started >= timeLimit) continue
        const elapsed = (dispatchedAt - started) / 1000
        attempt.actions++
        attempt.difficulty = attempt.actions >= difficulty
        if (attempt.actions >= actionLimit) {
          finish('budget_exhausted', undefined, dispatchedAt)
          attempt.exhausted = 'actions'
        }
        const index = attempt.actions.toString().padStart(3, '0')
        const before = screenshot
        const undoKey = action.kind === 'key' && (action.modifiers === 2 || action.modifiers === 4)
          && action.key.toLowerCase() === 'z'
        const gesture = { kind: action.kind, screen, target, ineffective: false, undo: undoKey || step.undo }
        attempt.gestures.push(gesture)
        const { path, ...publicAction } = action
        const dispatched = browser.act(action).catch(error => ({ error: error.message }))
        await actionLog(directory, {
          ...publicAction, phase: 'dispatched', index, intent, screen, target, notes: step.notes,
          elapsed_seconds: elapsed,
        })
        const result = await dispatched
        screenshot = await frame(index)
        gesture.ineffective = action.kind === 'click' && before === screenshot
        await actionLog(directory, { ...gesture, phase: 'observed', index, ...result })
        if (attempt.exhausted) break
      } else {
        if (step.notes) await actionLog(directory, { kind: 'observe', notes: step.notes })
        screenshot = await frame(`observe-${sequence}`)
      }
      if (clockExpired()) continue
      await channel.send(show('frame', ++sequence), stepSignal)
    }
  } catch (error) {
    if (attempt.status === 'budget_exhausted') {
      attempt.trace_error = error.message
    } else if (stepSignal?.aborted && !signal.aborted) {
      finish('budget_exhausted')
      attempt.exhausted = 'time'
    } else {
      finish(infrastructureFailure ? 'unexecuted' : 'execution_error', error)
    }
  } finally {
    if (browser) {
      try {
        const captured = await application.capture({ browser, attempt, signal })
        if (!captured || typeof captured !== 'object' || Array.isArray(captured)) {
          throw new Error('Application capture must return an object')
        }
        state = captured
      } catch (error) {
        attempt.observation_error = error.message
        if (attempt.status === 'submitted') attempt.status = 'execution_error'
      }
      try {
        await capture(browser, directory, 'final')
        state.browser_url = await browser.location()
      } catch (error) {
        attempt.trace_error ??= error.message
        if (attempt.status === 'submitted') attempt.status = 'execution_error'
      }
      Object.assign(attempt, browser.counts())
      try {
        await browser.close()
      } catch (error) {
        attempt.browser_cleanup_error = error.message
      }
    }
    try {
      await application?.close?.()
    } catch (error) {
      attempt.application_cleanup_error = error.message
      infrastructureFailure = true
    }
    await Promise.all([
      saveJson(join(directory, 'attempt.json'), attempt),
      saveJson(join(directory, 'versions.json'), versions),
      saveJson(join(directory, 'final-state.json'), state),
    ])
  }
  return { attempt, infrastructureFailure }
}
