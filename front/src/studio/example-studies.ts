import bridgeSource from '../../../data/examples/bridge/study.json' with { type: 'json' }
import originalInflowSource from '../../../data/examples/bridge/original-inflow.json' with { type: 'json' }
import reducedInflowSource from '../../../data/examples/bridge/reduced-inflow.json' with { type: 'json' }
import { sameValue } from '../comparison/model.ts'
import type { Signal } from '../prepare/conditions-model.ts'
import { example } from './api.ts'
import type { Example, Study } from './api.ts'

const bridgeStudy = bridgeSource as Study
const originalInflow = originalInflowSource as Signal
const reducedInflow = reducedInflowSource as Signal
const bridgeBed = bridgeStudy.domain.terrain_metadata?.bed
export const bridgeProbe = 'Bridge'

export const bridgeExample: Example = {
  id: 'bridge',
  name: 'Fictional bridge flood',
  model: 'swe_2d',
  description: 'Explore a rise in incoming flow through an invented channel with a bridge probe.',
}

export async function openExample(id: string, signal?: AbortSignal) {
  return id === bridgeExample.id ? bridgeStudy : example(id, signal)
}

export function isBridgeExercise(study: Study) {
  return study.model === 'swe_2d' && sameValue(study.domain.terrain_metadata?.bed, bridgeBed)
    && study.domain.probes?.some(probe => probe.id === bridgeProbe) === true
}

export function bridgeInflow(study: Study) {
  if (!isBridgeExercise(study)) return null
  const west = study.conditions.boundaries.filter(segment => segment.edge === 'west')
  const segment = west[0]
  if (west.length !== 1 || !segment) return null
  const { condition } = segment
  if (condition.kind !== 'hydraulic' || typeof condition.value !== 'object' || !('discharge' in condition.value)) return null
  const { discharge } = condition.value
  const signal = discharge.inflow_m2_s
  const label = sameValue(signal, originalInflow) ? 'Original incoming flow'
    : sameValue(signal, reducedInflow) ? 'Reduced incoming flow' : 'Edited incoming flow'
  return { segment, discharge, signal, label }
}

export function reyranBed(study: Study | null) {
  const bed = study?.domain?.terrain_metadata?.bed
  return study?.model === 'swe_2d' && study.domain?.projected_crs?.epsg === 2154 && bed?.kind === 'assumption'
    && typeof bed.description === 'string' && bed.description.startsWith('Fictional 85 m NGF release.') ? bed : undefined
}

export function checkReyranFile(source: string) {
  let study: Study | null
  try {
    study = JSON.parse(source) as Study | null
  } catch {
    throw new Error('Choose a prepared Reyran study in HydroFlow JSON format.')
  }
  const grid = study?.domain?.grid
  const numerics = study?.numerics
  const manning = numerics && typeof numerics === 'object' && 'dry_depth' in numerics ? numerics.manning : undefined
  const provenance = study?.domain?.terrain_metadata?.provenance
  const lidar = Array.isArray(provenance) && provenance.some(entry => typeof entry?.source === 'string'
    && entry.source.startsWith('IGN, MNT LiDAR HD'))
  if (!reyranBed(study) || !lidar || study?.domain?.terrain?.kind !== 'grid'
    || grid?.columns !== 400 || grid.rows !== 600 || grid.cell_width_m !== 5 || grid.cell_height_m !== 5
    || !manning || ![0.035, 0.045].includes(manning.default?.n) || manning.zones?.length !== 0) {
    throw new Error('Choose a prepared 5 m Reyran gorge study with the fictional release declaration and its supplied roughness.')
  }
}

export function examplePreset(study: Study) {
  if (bridgeInflow(study)?.label === 'Original incoming flow') {
    return { id: 'reduced-inflow', label: 'Reduced incoming flow' } as const
  }
  const manning = 'dry_depth' in study.numerics ? study.numerics.manning : undefined
  if (reyranBed(study) && manning?.default.n === 0.035 && manning.zones.length === 0) {
    return { id: 'reyran-roughness', label: 'Manning roughness 0.045', from: '0.035' } as const
  }
  return null
}

export function applyExamplePreset(study: Study): Study {
  const preset = examplePreset(study)
  const inflow = bridgeInflow(study)
  if (preset?.id === 'reduced-inflow' && inflow) {
    const boundaries = study.conditions.boundaries.map(segment => segment === inflow.segment ? {
      ...segment,
      condition: { kind: 'hydraulic' as const, value: { discharge: { ...inflow.discharge, inflow_m2_s: reducedInflow } } },
    } : segment)
    return { ...study, conditions: { ...study.conditions, boundaries } }
  }
  if (preset?.id === 'reyran-roughness' && 'dry_depth' in study.numerics && study.numerics.manning) {
    const { numerics } = study
    const manning = study.numerics.manning
    return { ...study, numerics: { ...numerics, manning: { ...manning, default: { ...manning.default, n: 0.045 } } } }
  }
  throw new Error('The prepared example input is unavailable for this study.')
}
