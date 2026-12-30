import { useMemo } from 'react'
import type { Study } from '../studio/api.ts'
import { sameValue } from './model.ts'

const names: Record<string, string> = {
  'model': 'Physical model',
  'conditions.duration_s': 'Simulated duration (s)',
  'conditions.start_time_utc': 'Start time (UTC)',
  'conditions.boundaries': 'Boundary conditions',
  'conditions.initial.depth_m': 'Initial water depth (m)',
  'conditions.initial.qx_m2_s': 'Initial eastward discharge per unit width (m²/s)',
  'conditions.initial.qy_m2_s': 'Initial northward discharge per unit width (m²/s)',
  'domain.probes': 'Probes',
  'domain.sections': 'Sections',
  'domain.projected_crs.epsg': 'Projected CRS (EPSG)',
  'domain.terrain.elevation_m': 'Terrain elevation (m)',
  'domain.terrain_metadata.bed': 'Bed assumption',
  'domain.exclusion_mask.excluded': 'Excluded cells',
  'numerics.manning.default.n': 'Manning roughness (s/m⅓)',
  'numerics.manning.default.source': 'Manning roughness source',
  'numerics.dry_depth': 'Dry depth threshold (m)',
  'numerics.cfl': 'Courant number',
  'numerics.gravity': 'Gravity (m/s²)',
  'numerics.threads': 'Worker threads',
  'outputs.every_steps': 'Output interval',
  'outputs.fields': 'Saved fields',
}

type Change = { path: string; left: unknown; right: unknown }

function entries(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : null
}

function differences(left: unknown, right: unknown, path = ''): Change[] {
  const a = entries(left)
  const b = entries(right)
  if (a && b) {
    return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap(key => {
      if (!path && (key === 'name' || key === 'schema_version')) return []
      return differences(a[key], b[key], path ? `${path}.${key}` : key)
    })
  }
  const expand = path === 'conditions.boundaries' || path === 'domain.probes' || path === 'domain.sections'
  if (expand && Array.isArray(left) && Array.isArray(right) && left.length === right.length) {
    return left.flatMap((item, index) => differences(item, right[index], `${path}.${index + 1}`))
  }
  return sameValue(left, right) ? [] : [{ path, left, right }]
}

function label(path: string) {
  if (names[path]) return names[path]
  const parts = path.split('.')
  const field = parts.pop()!
  const section = parts.join('.')
  const title = names[section] ?? parts.map(part => part.replaceAll('_', ' ')).join(' · ')
  return `${title} · ${field.replaceAll('_', ' ')}`
}

function Value({ value, reference }: { value: unknown; reference: unknown }) {
  if (value === undefined) return 'None recorded'
  if (typeof value !== 'object' || value === null) return String(value)
  if (Array.isArray(value) && value.length > 12) {
    const other = Array.isArray(reference) ? reference : []
    const first = value.findIndex((entry, i) => !sameValue(entry, other[i]))
    return <>{value.length} entries{first >= 0 && <> · Entry {first + 1} is <code>{JSON.stringify(value[first])}</code></>}</>
  }
  return <code>{JSON.stringify(value, (_key, item: unknown) =>
    Array.isArray(item) && item.length > 12 ? `${item.length} entries` : item)}</code>
}

export function Assumptions({ left, right }: { left: Study; right: Study }) {
  const changes = useMemo(() => differences(left, right), [left, right])
  return <section className="surface" aria-labelledby="assumptions-title">
    <div className="panel-heading"><h2 id="assumptions-title">Differing assumptions</h2></div>
    {changes.length ? <div className="comparison-table" role="region" aria-label="Differing assumptions" tabIndex={0}>
      <table data-testid="assumption-differences" aria-labelledby="assumptions-title">
        <thead><tr><th scope="col">Setting</th><th scope="col">A · Original</th><th scope="col">B · Variant</th></tr></thead>
        <tbody>{changes.map(change => <tr key={change.path} data-setting={change.path}>
          <th scope="row">{label(change.path)}</th>
          <td><Value value={change.left} reference={change.right} /></td>
          <td><Value value={change.right} reference={change.left} /></td>
        </tr>)}</tbody>
      </table>
    </div> : <p className="comparison-note">The recorded assumptions match.</p>}
  </section>
}
