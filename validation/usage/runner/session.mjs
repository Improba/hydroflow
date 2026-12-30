import { once } from 'node:events'
import { createInterface } from 'node:readline'

export const notesFields = ['help_requests', 'expressed_doubts', 'unfamiliar_words', 'error_messages']
const namedKeys = new Set([
  'Tab', 'Enter', 'Escape', 'Backspace', 'Delete', 'Home', 'End', 'PageUp', 'PageDown',
  'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', ' ',
])
const modifiers = { Alt: 1, Control: 2, Meta: 4, Shift: 8 }

export function sessionChannel(input, output) {
  const lines = createInterface({ input, crlfDelay: Infinity })
  const queue = []
  lines.on('line', line => {
    queue.push(line)
    if (queue.length > 32) lines.close()
  })
  let ended = false
  lines.on('close', () => { ended = true })
  return {
    async send(message, signal) {
      if (!output.write(JSON.stringify(message) + '\n')) await once(output, 'drain', { signal })
    },
    async read(signal) {
      while (queue.length === 0 && !ended) {
        const waiting = new AbortController()
        const abort = AbortSignal.any([signal, waiting.signal])
        try {
          await Promise.race([
            once(lines, 'line', { signal: abort }), once(lines, 'close', { signal: abort }),
          ])
        } finally {
          waiting.abort()
        }
      }
      signal.throwIfAborted()
      if (ended) throw new Error('Tester coordinator closed the response channel')
      const line = queue.shift()
      if (line.length > 65536) throw new Error('Tester message is too large')
      return JSON.parse(line)
    },
    close() { lines.close() },
  }
}

function short(value) {
  return typeof value === 'string' && value.length <= 2048
}

function point(value, viewport) {
  return Array.isArray(value) && value.length === 2 && value.every(Number.isInteger)
    && value[0] >= 0 && value[0] < viewport.width && value[1] >= 0 && value[1] < viewport.height
}

function browserAction(value, viewport, files, chooser) {
  switch (value.kind) {
    case 'click':
      if (point(value.from, viewport)) return { kind: 'click', from: value.from }
      break
    case 'drag':
      if (point(value.from, viewport) && point(value.to, viewport)) {
        return { kind: 'drag', from: value.from, to: value.to }
      }
      break
    case 'type':
      if (short(value.text)) return { kind: 'type', text: value.text }
      break
    case 'key':
      if ((namedKeys.has(value.key) || /^[a-z0-9]$/i.test(value.key))
          && Array.isArray(value.modifiers) && value.modifiers.every(key => Object.hasOwn(modifiers, key))) {
        const mask = value.modifiers.reduce((mask, key) => mask | modifiers[key], 0)
        return { kind: 'key', key: value.key, modifiers: mask }
      }
      break
    case 'choose_file':
      if (chooser && files.has(value.name)) {
        return { kind: 'choose_file', name: value.name, path: files.get(value.name) }
      }
      break
  }
  throw new Error('Invalid browser gesture')
}

export function parseStep(message, viewport, files, chooser) {
  if (!message || typeof message !== 'object') throw new Error('Invalid tester message')
  const { type, answers, notes } = message
  if (notes !== undefined && (!notes || typeof notes !== 'object' || Array.isArray(notes)
      || Object.entries(notes).some(([field, entries]) => !notesFields.includes(field)
        || !Array.isArray(entries) || entries.length > 32 || !entries.every(short)))) {
    throw new Error('Invalid tester notes')
  }
  if (type === 'observe' || type === 'abandon') return { type, notes }
  if (type === 'submit' && Array.isArray(answers) && answers.length <= 64) return { type, notes, answers }
  if (type === 'gesture' && message.action && [message.screen, message.target, message.intent].every(short)) {
    const action = browserAction(message.action, viewport, files, chooser)
    const { screen, target, intent } = message
    return { type, action, notes, screen, target, intent, undo: message.undo === true }
  }
  throw new Error('Expected observe, gesture, submit, or abandon')
}
