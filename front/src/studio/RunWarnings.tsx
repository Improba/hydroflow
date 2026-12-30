import { Icon } from './Icon.tsx'
import { describeOutletWarning } from './run-warnings.ts'

export function RunWarnings({ warnings }: { warnings: readonly string[] }) {
  if (!warnings.length) return null
  return <ul className="warning-list" aria-label="Run warning messages">
    {warnings.map((warning, index) => <li key={`${index}-${warning}`}>
      <Icon name="limits" /><span>{describeOutletWarning(warning) ?? warning}</span>
    </li>)}
  </ul>
}
