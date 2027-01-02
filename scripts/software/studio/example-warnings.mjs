import assert from 'node:assert/strict'

// Both runs can have the same warning count and types at different times.
// Recover the time independently from each run's archived warning.
export function checkWarnings(messages, displayed) {
  assert.equal(displayed.length, messages.length)
  for (const [index, raw] of messages.entries()) {
    const [kind, suffix] = raw.split(' from t=')
    const expected = new Map([
      ['Free outflow admitted backflow', 'Water entered through a free outlet.'],
      ['Free outflow used approximate critical or subcritical extrapolation',
        'Free outflow used an approximate boundary condition, so the result may depend on the initial water.'],
    ]).get(kind)
    if (!expected) {
      assert.equal(displayed[index], raw)
      continue
    }
    const seconds = Number(suffix.split(' s.')[0])
    assert.ok(Number.isFinite(seconds) && seconds >= 0)
    const text = displayed[index]
    assert.ok(text.startsWith(expected), `Unexpected outlet warning: ${text}`)
    const stamp = text.match(/First recorded at ([0-9,.]+) s of simulated time\.$/)
    if (seconds > 0 && seconds < 0.01) {
      assert.ok(text.endsWith('First recorded before 0.01 s of simulated time.'))
    } else {
      assert.ok(stamp, `Missing simulated time: ${text}`)
      const actual = Number(stamp[1].replaceAll(',', ''))
      assert.ok(Math.abs(seconds - actual) <= 0.0050000001, `${actual} s differs from ${seconds} s`)
    }
  }
}
