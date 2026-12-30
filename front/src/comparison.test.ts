import assert from 'node:assert/strict'
import { test } from 'node:test'
import { peakDifference } from './comparison/model.ts'

test('subtracts the saved peaks even when they occur at different times', () => {
  const a = { value: 1.5, frame_index: 0, elapsed_s: 0 }
  const b = { value: 1.25, frame_index: 2, elapsed_s: 8 }
  assert.deepEqual(peakDifference(a, b), { value: -0.25, direction: 'Lower in B' })
  assert.deepEqual(peakDifference(b, a), { value: 0.25, direction: 'Higher in B' })
  assert.deepEqual(peakDifference(a, { ...b, value: 1.5 }), { value: 0, direction: 'Same in both runs' })
})

test('withholds the difference when either peak is unavailable', () => {
  const peak = { value: 0, frame_index: 0, elapsed_s: 0 }
  assert.equal(peakDifference(null, peak), null)
  assert.equal(peakDifference(peak, null), null)
  assert.equal(peakDifference(peak, { ...peak, value: Infinity }), null)
})
