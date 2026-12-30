import { createHash } from 'node:crypto'
import { createReadStream } from 'node:fs'
import { lstat, readFile, readdir, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { isDeepStrictEqual as equal } from 'node:util'

export const sha256 = bytes => createHash('sha256').update(bytes).digest('hex')
const hex = /^[0-9a-f]{64}$/
const checkpointName = token => 'checkpoint-' + token + '.json'
const claimName = token => 'resumed-' + token
const terminal = new Set(['submitted', 'tester_abandoned', 'budget_exhausted', 'execution_error'])
export const readJson = async path => JSON.parse(await readFile(path, 'utf8'))

function requireValue(value, message) {
  if (!value) throw new Error(message)
}

// Include empty directories and every regular file. Reject links and special files.
export async function inventory(root) {
  const entries = []
  async function visit(name) {
    const path = join(root, name)
    const stat = await lstat(path)
    if (stat.isDirectory()) {
      entries.push([name, 'directory'])
      for (const child of (await readdir(path)).sort()) await visit(join(name, child))
    } else {
      requireValue(stat.isFile(), 'Nonregular evidence entry: ' + path)
      const hash = createHash('sha256')
      for await (const bytes of createReadStream(path)) hash.update(bytes)
      entries.push([name, hash.digest('hex')])
    }
  }
  await visit('')
  return entries
}

export class Segment {
  constructor({ directory, plan, pins, score }) {
    Object.assign(this, { directory, plan, pins, score })
    this.completed = []
    this.history = []
    this.sessions = new Set()
  }

  async baseEvidence() {
    const path = join(this.directory, 'batch.json')
    requireValue(equal(await readJson(path), this.plan), 'Scheduled plan differs from batch.json')
    return { batch: await inventory(path), fixtures: await inventory(join(this.directory, 'fixtures')) }
  }

  async record(row, rescore = false) {
    requireValue(this.plan.schedule[this.completed.length]?.id === row.id, 'Attempt outside scheduled prefix')
    const path = join(this.directory, row.id)
    const files = await inventory(path)
    const names = new Set(files.filter(([, digest]) => digest !== 'directory').map(([name]) => name))
    for (const name of ['actions.jsonl', 'network.jsonl', 'console.jsonl', 'attempt.json', 'versions.json',
      'final-state.json', 'score.json', 'screenshots/start.png', 'screenshots/final.png']) {
      requireValue(names.has(name), 'Incomplete attempt ' + row.id + ': ' + name)
    }
    const attempt = await readJson(join(path, 'attempt.json'))
    const versions = await readJson(join(path, 'versions.json'))
    requireValue(Object.keys(row).every(key => equal(row[key], attempt[key])) && terminal.has(attempt.status)
      && !attempt.trace_error && !attempt.browser_cleanup_error && Number.isSafeInteger(attempt.actions) && attempt.actions >= 0,
      'Incomplete or mismatched attempt: ' + row.id)
    for (let i = 1; i <= attempt.actions; i++) {
      requireValue(names.has('screenshots/' + String(i).padStart(3, '0') + '.png'), 'Missing action screenshot')
    }
    requireValue(versions.commit === this.pins.commit && versions.dirty === false &&
      Object.entries(row.tester).every(([key, value]) => versions[key] === value) &&
      typeof versions.isolation === 'string' && versions.isolation.trim() &&
      typeof versions.session_id === 'string' && versions.session_id.trim() &&
      !this.sessions.has(versions.session_id), 'Missing, changed or reused session identity: ' + row.id)
    if (rescore) {
      requireValue(equal(await readJson(join(path, 'score.json')), await this.score(path)),
        'Prior score differs from independent recomputation: ' + row.id)
    }
    this.sessions.add(versions.session_id)
    this.completed.push({ id: row.id, session_id: versions.session_id, files })
  }

  async receipt(name) {
    const path = join(this.directory, name)
    requireValue((await lstat(path)).isFile(), 'Expected regular checkpoint file: ' + name)
    return readFile(path)
  }

  async verifyLayout(history, count, pending) {
    const expected = ['fixtures', 'batch.json', ...this.plan.schedule.slice(0, count).map(row => row.id)]
    for (const token of history) {
      requireValue(hex.test(token), 'Invalid previous checkpoint token')
      const name = checkpointName(token), claim = claimName(token)
      requireValue(sha256(await this.receipt(name)) === token &&
        (await this.receipt(claim)).toString() === token, 'Changed checkpoint history')
      expected.push(name, claim)
    }
    if (pending) expected.push(checkpointName(pending))
    requireValue(equal((await readdir(this.directory)).sort(), expected.sort()),
      'Unexpected trace entry, incomplete attempt or consumed checkpoint')
  }

  async resume(token) {
    requireValue(hex.test(token), 'Expected the checkpoint SHA-256 from the paused message')
    const bytes = await this.receipt(checkpointName(token))
    requireValue(sha256(bytes) === token, 'Checkpoint SHA-256 mismatch')
    const saved = JSON.parse(bytes)
    requireValue(saved.version === 1 && saved.directory === this.directory && equal(saved.pins, this.pins), 'Checkpoint harness identity differs')
    const count = saved.completed.length
    requireValue(count > 0 && count < this.plan.schedule.length &&
      saved.next_id === this.plan.schedule[count].id, 'Invalid schedule prefix')
    this.base = await this.baseEvidence()
    await this.verifyLayout(saved.history, count, token)
    requireValue(equal(this.base, saved.base), 'Batch or fixture evidence changed')
    for (const row of this.plan.schedule.slice(0, count)) await this.record(row, true)
    requireValue(equal(this.completed, saved.completed), 'Previously sealed attempt evidence changed')
    // Claim only after verification. Two concurrent resumes cannot acquire the same receipt.
    await writeFile(join(this.directory, claimName(token)), token, { mode: 0o600, flag: 'wx' })
    this.history = [...saved.history, token]
  }

  async verify(count = this.completed.length) {
    await this.verifyLayout(this.history, count)
    requireValue(equal(this.base, await this.baseEvidence()), 'Batch or fixture evidence changed')
    for (const row of this.completed) {
      requireValue(equal(row.files, await inventory(join(this.directory, row.id))), 'Attempt evidence changed: ' + row.id)
    }
  }

  async pause() {
    const completed = this.completed.length
    requireValue(completed > 0 && completed < this.plan.schedule.length, 'Cannot pause at this boundary')
    await this.verify()
    const next_id = this.plan.schedule[completed].id
    const bytes = JSON.stringify({ version: 1, directory: this.directory, pins: this.pins, base: this.base,
      history: this.history, completed: this.completed, next_id }) + '\n'
    const token = sha256(bytes)
    await writeFile(join(this.directory, checkpointName(token)), bytes, { mode: 0o600, flag: 'wx' })
    return { type: 'paused', completed, next_id, checkpoint_sha256: token }
  }
}
