import bridgeSource from '../../../data/examples/bridge/study.json' with { type: 'json' }
import originalInflowSource from '../../../data/examples/bridge/original-inflow.json' with { type: 'json' }
import reducedInflowSource from '../../../data/examples/bridge/reduced-inflow.json' with { type: 'json' }
import reyranManifest from '../../../data/examples/reyran/manifest.json' with { type: 'json' }
import { sameValue } from '../comparison/model.ts'
import type { Signal } from '../prepare/conditions-model.ts'
import { example } from './api.ts'
import type { Example, Study } from './api.ts'

const bridgeStudy = bridgeSource as Study
const originalInflow = originalInflowSource as Signal
const reducedInflow = reducedInflowSource as Signal
const bridgeBed = bridgeStudy.domain.terrain_metadata?.bed
const bridgeProbe = 'Bridge'
const preparedReyranInputs = [reyranManifest.inputs.baseline, reyranManifest.inputs.rougher]
const bridgeInflowChanges = reducedInflowSource.series.samples.flatMap(({ time_s, value }) => {
  const original = originalInflowSource.series.samples.find(sample => sample.time_s === time_s)
  return original && original.value !== value ? [{ time: time_s, from: original.value, to: value }] : []
})

export const bridgeExample: Example = {
  id: 'bridge',
  name: 'Fictional bridge flood',
  model: 'swe_2d',
  description: 'Explore a rise in incoming flow through an invented channel with a bridge probe.',
}

export async function openExample(id: string, signal?: AbortSignal) {
  return id === bridgeExample.id ? bridgeStudy : example(id, signal)
}

function isBridgeExercise(study: Study) {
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

export async function readReyranFile(file: Blob) {
  const expected = preparedReyranInputs.find(input => input.input_bytes === file.size)
  const message = 'Choose a prepared Reyran baseline or rougher file that matches the example manifest. Use Open study file for an edited study.'
  if (!expected) throw new Error(message)
  const bytes = await file.arrayBuffer()
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))
  const hexadecimal = Array.from(digest, byte => byte.toString(16).padStart(2, '0')).join('')
  if (hexadecimal !== expected.input_sha256) throw new Error(message)
  return new TextDecoder().decode(bytes)
}

export function examplePreset(study: Study) {
  if (bridgeInflow(study)?.label === 'Original incoming flow') {
    return { id: 'reduced-inflow', label: 'Reduced incoming flow', changes: bridgeInflowChanges } as const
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
