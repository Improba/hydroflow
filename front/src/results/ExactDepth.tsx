import { savedDepthText } from './peak-depth.ts'
import type { Peak } from './types.ts'

export function ExactDepth({ peak, unit, testId }: { peak: NonNullable<Peak>; unit: string; testId: string }) {
  return <details className="exact-depth">
    <summary>Exact saved peak depth</summary>
    <span data-testid={testId} data-value={peak.value} data-elapsed={peak.elapsed_s}>
      {savedDepthText(peak, unit, 'exact')}
    </span>
  </details>
}
