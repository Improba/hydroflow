import assert from 'node:assert/strict'
import { afterEach, test } from 'node:test'
import { readChoice, sentence } from './draft/draft.ts'
import { exact, firstLanguage, learn, message, plain, say, setLanguage, shownNumber, typedNumber } from './lang/index.ts'
import { fr } from './lang/fr/index.ts'
import { number, readDecimal } from './studio/grid.ts'

afterEach(() => setLanguage('en'))

/** Every French sentence, with sample values in those that take some. */
function sentences(texts: unknown): string[] {
  if (typeof texts === 'string') return [texts]
  if (typeof texts === 'function') {
    try { return sentences((texts as (...values: unknown[]) => unknown)('1', '2', '3', '4', '5')) } catch { return [] }
  }
  return texts && typeof texts === 'object' ? Object.values(texts).flatMap(sentences) : []
}

test('the browser language is the first choice, and English stands for every other one', () => {
  assert.equal(firstLanguage(null, ['fr-CA', 'en']), 'fr')
  assert.equal(firstLanguage(null, ['de-DE']), 'en')
  assert.equal(firstLanguage('en', ['fr-FR']), 'en')
})

test('numbers follow the language and can be typed again', () => {
  assert.deepEqual([number(1234.5), exact(0.002)], ['1\u202f234.5', '0.002'])
  setLanguage('fr')
  assert.deepEqual([number(1234.5), exact(0.002)], ['1\u202f234,5', '0,002'])
  const typed = (text: string) => readDecimal(typedNumber(text))
  for (const language of ['en', 'fr'] as const) {
    setLanguage(language)
    for (const value of [9.81, 1234.5, 1234, -0.00025, 1e-7, 240000, 1003000.25, 6273999.75]) {
      assert.deepEqual([number(value), exact(value)].map(typed), [value, value])
    }
    // A comma separates thousands for some English readers: it is never guessed.
    const comma = (value: number) => language === 'fr' ? value : NaN
    assert.deepEqual(['9,81', '9.81', '1 234,5', '1234.5', '1,234', '2,5e-3'].map(typed),
      [comma(9.81), 9.81, comma(1234.5), 1234.5, comma(1.234), comma(0.0025)])
    for (const unclear of ['1,234.5', '1.234,5', '1,234,567', '1.234.567', '12 5', '1 23', '', 'm']) assert.ok(Number.isNaN(typed(unclear)), unclear)
  }
  // A text reads in the language where it was typed, whatever the language when it is saved.
  const french = typedNumber('50,5')
  setLanguage('en')
  const english = typedNumber('1,234')
  assert.deepEqual([readDecimal(french), shownNumber(french)], [50.5, '50.5'])
  setLanguage('fr')
  assert.deepEqual([readDecimal(english), shownNumber(english), shownNumber(french)], [NaN, '1,234', '50,5'])
  const reading = { max_depth_m: 1.2, max_depth_time_s: 90, elapsed_s: 900, quality: 'complete', thresholds: [] }
  assert.match(sentence(reading as unknown as Parameters<typeof sentence>[0]), /1,20\u00a0m, 90 s après le départ/u)
})

test('a sentence of the server is said by its code, and stays in English without one', () => {
  const slope = 'No river slope given, north side, 12.5 m wide: its level may be too low.'
  const wrong = 'Correct places: two places have the same name. Nothing was saved.'
  learn({ codes: {
    [slope]: { code: 'river_no_slope', values: [{ code: 'side_width', values: ['north', '12.5'] }] },
    [wrong]: { code: 'refused', values: ['places', { code: 'places_same_name', values: [] }] },
    'Newer server.': { code: 'not_known_here', values: [] },
  } })
  assert.equal(say(slope), slope)
  assert.equal(plain(`${wrong} (HTTP 400)`), 'Two places have the same name.')
  setLanguage('fr')
  assert.match(say(slope), /côté nord, sur 12,5\u00a0m de large/u)
  assert.equal(plain(`${wrong} (HTTP 400)`), 'Deux lieux portent le même nom. Donnez à chacun le sien.')
  for (const text of ['Something else. (HTTP 500)', 'Newer server.']) assert.equal(say(text), text)
})

test('a run warning about an outlet says what happened at a readable time', () => {
  const warning = 'Free outflow admitted backflow from t=5.679935931195396e2 s. Review it.'
  learn({ codes: { [warning]: { code: 'outflow_backflow', values: ['5.679935931195396e2'] } } })
  assert.equal(plain(warning), 'Water entered through a free outlet. First recorded at 567.9935931195396 s of simulated time.')
  setLanguage('fr')
  assert.match(plain(warning), /à partir de t\u00a0=\u00a0567,9935931195396\u00a0s/u)
})

test('a message kept in a state follows a change of language', () => {
  const option = { kind: 'slope', label: '', fields: [{ name: 'slope', label: (texts: typeof fr) => texts.draft.water.slope }] }
  const kept = readChoice('kind', option, {}).wrong!
  assert.equal(kept, 'Not saved yet. Still to fill in: Slope after the edge (m/m)')
  setLanguage('fr')
  assert.equal(plain(kept), 'Pas encore enregistré. Reste à remplir\u00a0: Pente après le bord (m/m)')
  assert.equal(say(message(texts => texts.draft.refused.waiting)), 'Pas encore enregistré.')
})

test('French keeps its marks on the line of the word before', () => {
  const wrong = sentences(fr).filter(text => / [;:?!»%]|« |['"]/u.test(text))
  assert.deepEqual(wrong, [])
})
