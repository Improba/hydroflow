import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import test from 'node:test'
import ts from 'typescript'

const root = new URL('.', import.meta.url)
const shown = new Set(['aria-label', 'title', 'placeholder', 'label', 'alt', 'closeText'])
/** Names, units and symbols that are the same in every language. */
const same = /\b(?:HydroFlow|Studio|UTC|EPSG|Lambert-93|NGF-IGN69|SHA-256|NaN|mm?|ms|[kMG]?B|s)\b/gu

/** The texts that a component writes itself: between tags, in the attributes a person reads, and in the branches of both. */
function written(name: string, source: string) {
  const found: string[] = []
  const check = (text: string) => { if (/\p{L}{2}/u.test(text.replace(same, ''))) found.push(text.trim()) }
  const branches = (node: ts.Node | undefined) => {
    if (!node) return
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) check(node.text)
    else if (ts.isTemplateExpression(node)) [node.head, ...node.templateSpans.map(span => span.literal)].forEach(part => check(part.text))
    else if (ts.isConditionalExpression(node)) [node.whenTrue, node.whenFalse].forEach(branches)
    else if (ts.isBinaryExpression(node)) branches(node.right)
    else if (ts.isParenthesizedExpression(node)) branches(node.expression)
  }
  const visit = (node: ts.Node) => {
    if (ts.isJsxText(node)) check(node.text)
    else if (ts.isJsxExpression(node) && !ts.isJsxAttribute(node.parent)) branches(node.expression)
    else if (ts.isJsxAttribute(node) && shown.has(node.name.getText())) {
      branches(node.initializer && ts.isJsxExpression(node.initializer) ? node.initializer.expression : node.initializer)
    }
    ts.forEachChild(node, visit)
  }
  visit(ts.createSourceFile(name, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX))
  return found
}

test('no component writes its own text', () => {
  const sample = '<p title="Run it">{late ? "Too late" : `${n} cells`} m <b className="big">UTC</b></p>'
  assert.deepEqual(written('sample.tsx', sample), ['Run it', 'Too late', 'cells'])
  const files = readdirSync(root, { recursive: true, encoding: 'utf8' }).filter(name => name.endsWith('.tsx'))
  assert.ok(files.length > 20)
  const found = files.flatMap(name => written(name, readFileSync(new URL(name, root), 'utf8')).map(text => `${name}: ${text}`))
  assert.deepEqual(found, [])
})
