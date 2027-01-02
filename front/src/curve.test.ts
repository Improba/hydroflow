import assert from 'node:assert/strict'
import { afterEach, test } from 'node:test'
import { otherUnit, pasted, readCurve, readTable, shownTable, typedCurve, typedTable } from './draft/curve.ts'
import type { Saved } from './draft/curve.ts'
import { curveText, readChoice, returnedWater, typedChoice, volume } from './draft/draft.ts'
import type { DraftView } from './draft/draft.ts'
import { setLanguage, wholeDuration } from './lang/index.ts'

afterEach(() => setLanguage('en'))
const label = () => 'Discharge'

test('a table with decimal commas gives the same points whatever the language afterwards', () => {
  setLanguage('fr')
  const typed = typedTable('"Temps (h)";Débit, moyen\r\n0;50\r\n1,5;1\u00a0200,25\r\n\r\n72;80;\r\n')
  for (const language of ['fr', 'en'] as const) {
    setLanguage(language)
    assert.deepEqual(readTable(typed, 3600, 0), { points: [[0, 50], [5400, 1200.25], [259200, 80]], titles: 'Temps (h) ; Débit, moyen' })
  }
  assert.match(shownTable(typed), /1\.5;1\u00a0200\.25/u)
  setLanguage('fr')
  assert.match(shownTable(typed), /1,5;1\u00a0200,25/u)
  const entry = readCurve({ mode: 'series', unit: '60', text: typedTable('0\t1\n0,1\t2') }, label, 0)
  assert.deepEqual(entry.value, { series: [[0, 1], [6, 2]] })
})

test('a line that could mean two things is shown and refused', () => {
  for (const [text, why] of [
    ['0;50\n1,5;60', /^Line 2, “1,5 ; 60”: Enter a number/], ['0\t50\n1\t1,200.5', /^Line 2, .*Enter a number/],
    ['0;50\n1 60', /^Line 2, “1 60”: Two columns/], ['0;50;3', /^Line 1, .*Two columns/], ['0,50', /Two columns/], ['0;', /Two columns/],
    ['Time;Flow\nh;m3/s\n0;5', /^Line 2, .*Enter a number/], ['1;50', /first time must be 0/], ['0;50\n2;60\n2;70', /^Line 3, .*later/],
    ['0;50\n1;-2', /^Line 2, .*below zero/], ['2021-02-03 14:00;50', /does not read dates/], ['Time;Q\n03/02/2021 14:00;50', /does not read dates/], ['0;50\n01:30;60', /does not read dates/],
  ] as const) assert.match(readTable(typedTable(text), 3600, 0).wrong!, why)
  assert.match(readCurve({ mode: 'series', text: 'Time;Flow' }, label).wrong!, /Still to fill in: Discharge/)
  assert.deepEqual(readTable('0;-2', 60).points, [[0, -2]])
})

test('a series given elsewhere comes back in the box without any change', () => {
  for (const series of [[[0, 50], [108000, 1200.5]], [[0, 1], [100, 2], [100.001, 3]], [[0, 1], [600, 2]]]) {
    assert.deepEqual(readCurve(typedCurve({ series }), label).value, { series })
  }
  assert.equal(typedCurve({ series: [[0, 1], [5400, 2]] }).text, '0\t1\n1.5\t2')
  assert.equal(readCurve(typedCurve(50), label).value, 50)
})

test('a flood is said with its peak and its volume', () => {
  const flood = { answer: 'discharge_m3_s', lowest: 50, highest: 1200, highest_time_s: 108000, volume_m3: 2.1e8 }
  assert.equal(curveText(flood), 'from 50 to 1\u202f200 m³/s, peak after 30 h, 210 million m³')
  setLanguage('fr')
  assert.equal(curveText(flood).replace(/\s/gu, ' '), 'de 50 à 1 200 m³/s, pointe après 30 h, 210 millions de m³')
  assert.deepEqual([volume(1.24e6), volume(108000)].map(text => text.replace(/\s/gu, ' ')), ['1,24 million de m³', '108 000 m³'])
})

test('a cell that nobody changed keeps its first reading', () => {
  setLanguage('fr')
  const edited = typedTable('0;1,234\n1;100', '0;1,234\n1;10', '0;1,234\n1;10', 13)
  assert.match(readTable(edited, 3600).wrong!, /^Line 1, .* other language/)
  assert.equal(typedTable('0;1,23\n1;100', edited, edited, 6), '0;1.23\n1;100')
  // The first of two equal texts goes. The other stays refused.
  assert.equal(typedTable('0\t1,234', '0\t1.234\t1,234', '0\t1,234\t1,234', 2), '0\t1,234')
})

test('times are exact products, and quotes or commas of a CSV file are read only when they are clear', () => {
  assert.deepEqual(readTable('0;1\n0.999999;1\n1.1;2\n1 000;4', 3600).points.map(([time]) => time), [0, 3599.9964, 3960, 3.6e6])
  const read = (text: string) => readTable(typedTable(pasted(text)), 60)
  assert.deepEqual(read('Time,Flow\r\n"0","50"\r\n1,60\r\n'), { points: [[0, 50], [60, 60]], titles: 'Time ; Flow' })
  for (const unclear of ['0;"1""2"\n1;0', '"0;5"', '0,50\n1,60', 'Time,Flow\n0,50\n1,5,60', 'Time,Flow\n"0,50"', 'Flow, mean\n0,50']) assert.ok(read(unclear).wrong, unclear)
})

test('a saved level comes back after another choice', () => {
  for (const level_m of [{ series: [[0, 2], [60, 3]] }, 98.5] satisfies Saved[]) {
    const free = readChoice('kind', { kind: 'free', label: '', fields: [] }, typedChoice({ kind: 'level', level_m }, typedCurve(level_m)))
    assert.deepEqual(readCurve(free.typed, label).value, level_m)
  }
})

test('seconds, other units and returned water are never hidden', () => {
  assert.deepEqual([7201, 7236, 5400, 59.99994, 0].map(wholeDuration), ['2 h 1 s', '2 h 36 s', '1 h 30 min', '59.99994 s', '0 s'])
  assert.deepEqual([otherUnit('Temps (h) ; Débit minimal', 3600), otherUnit('Temps (h) ; Q', 60), otherUnit('Temps (min) ; Q', 3600), otherUnit('Time ; Q', 60)], [false, true, true, false])
  const view = { answers: { outflow: { kind: 'level', level_m: 1 } }, curves: [{ answer: 'discharge_m3_s', volume_m3: 0 }] } as unknown as DraftView
  assert.deepEqual([returnedWater(view, 151.0228), returnedWater(view, 0)], [['151 m³', '0 m³'], null])
})
