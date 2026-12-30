import assert from 'node:assert/strict'
import { test } from 'node:test'
import { evidenceBlocks, evidenceInline, linkedEvidence } from './studio/evidence-markdown.ts'

test('evidence prose joins source wrapping and preserves emphasis, code, titles and line breaks', () => {
  const source = 'Two\nlines, **measured**, *expected*, `depth`, [model sheet](models/shallow-water-2d.md)<br> next.'
  assert.deepEqual(evidenceInline(source), [
    { kind: 'text', text: 'Two lines, ' },
    { kind: 'strong', text: 'measured' },
    { kind: 'text', text: ', ' },
    { kind: 'emphasis', text: 'expected' },
    { kind: 'text', text: ', ' },
    { kind: 'code', text: 'depth' },
    { kind: 'text', text: ', ' },
    { kind: 'reference', text: 'model sheet', target: 'models/shallow-water-2d.md' },
    { kind: 'break' },
    { kind: 'text', text: ' next.' },
  ])
  assert.deepEqual(evidenceInline('First  \nsecond &#40;source&#41;'), [
    { kind: 'text', text: 'First' }, { kind: 'break' }, { kind: 'text', text: 'second (source)' },
  ])
})

test('the bundled documentation structure preserves headings, wrapped lists, tables and code fences', () => {
  assert.deepEqual(evidenceBlocks([
    '# Known limits', 'Scope text', '', '- An item', '  wrapped by the source.', '- Another item', '',
    '| Field | Units |', '|---|---|', '| `depth` | m |', '', '```text', 'h >= 0', '', 'm/s', '```',
  ].join('\n')), [
    { kind: 'heading', level: 1, text: 'Known limits' },
    { kind: 'paragraph', text: 'Scope text' },
    { kind: 'unordered-list', items: ['An item\nwrapped by the source.', 'Another item'] },
    { kind: 'table', headers: ['Field', 'Units'], rows: [['`depth`', 'm']] },
    { kind: 'code', text: 'h >= 0\n\nm/s' },
  ])
})

test('evidence links only navigate to bundled documents and treat markup as inert text', () => {
  const source = 'docs/science/limits.md'
  assert.equal(linkedEvidence(source, 'validation.md'), 'matrix')
  assert.equal(linkedEvidence(source, 'models/shallow-water-2d.md#7-diagnostics'), 'sheet')
  for (const target of ['#current-implementation', 'bibliography.md', 'https://example.test/docs/science/validation.md',
    '//example.test/docs/science/validation.md', 'javascript:alert(1)', 'data:text/html,test']) {
    assert.equal(linkedEvidence(source, target), undefined, target)
  }
  assert.deepEqual(evidenceInline('<img src=x onerror=alert(1)>'), [{ kind: 'text', text: '<img src=x onerror=alert(1)>' }])
  assert.deepEqual(evidenceInline('[Read case](javascript:alert(1))'), [
    { kind: 'reference', text: 'Read case', target: 'javascript:alert(1)' },
  ])
})
