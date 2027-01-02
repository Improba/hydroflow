import { exact, format, t } from '../lang/index.ts'
import type { Peak } from './types.ts'

export function savedDepthText(peak: Peak, unit: string, precision: 'rounded' | 'exact') {
  if (!peak) return t().common.unavailable
  const value = precision === 'rounded' ? format(peak.value, { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false }) : exact(peak.value)
  return t().common.at(`${value} ${unit}`, exact(peak.elapsed_s))
}
