import assert from 'node:assert/strict'
import { afterEach, test } from 'node:test'
import { readCurve, readTable, shownTable, typedCurve, typedTable } from './draft/curve.ts'
import { curveText, volume } from './draft/draft.ts'
import { setLanguage } from './lang/index.ts'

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
