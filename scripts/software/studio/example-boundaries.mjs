import assert from 'node:assert/strict'

const conditionLabels = {
  wall: 'Mirror wall',
  outflow: 'Free outflow',
  level: 'Prescribed level',
  discharge: 'Prescribed inflow',
  supercritical_inflow: 'Supercritical inflow',
  periodic: 'Periodic',
  open: 'Open',
}

export async function checkBoundaryLabels(list, segments) {
  const rows = list.getByRole('listitem')
  assert.equal(await rows.count(), segments.length, 'Number of displayed boundary segments')
  for (const [index, segment] of segments.entries()) {
    const { edge, start_index, end_index_exclusive, condition } = segment
    const edgeLabel = edge.charAt(0).toUpperCase() + edge.slice(1)
    const range = `${edgeLabel} · cells ${start_index + 1}–${end_index_exclusive}`
    const definition = condition.kind === 'hydraulic' ? condition.value : condition.kind
    const key = typeof definition === 'string' ? definition : Object.keys(definition)[0]
    const label = conditionLabels[key]
    assert.ok(label, `Unknown boundary condition for ${range}`)
    const row = rows.nth(index)
    await row.getByText(range, { exact: true }).waitFor({ state: 'visible' })
    await row.getByText(label, { exact: true }).waitFor({ state: 'visible' })
  }
}
