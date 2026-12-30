import type { Peak } from './types.ts'

export function savedDepthText(peak: Peak, unit: string, precision: 'rounded' | 'exact') {
  if (!peak) return 'Unavailable'
  const value = precision === 'rounded' ? peak.value.toFixed(2) : String(peak.value)
  return `${value} ${unit} at ${peak.elapsed_s} s`
}
