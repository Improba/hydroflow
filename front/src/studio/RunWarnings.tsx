import { plain, t } from '../lang/index.ts'
import { Icon } from './Icon.tsx'

export function RunWarnings({ warnings }: { warnings: readonly string[] }) {
  if (!warnings.length) return null
  return <ul className="warning-list" aria-label={t().workspace.details.warningList}>
    {warnings.map((warning, index) => <li key={`${index}-${warning}`}>
      <Icon name="limits" /><span>{plain(warning)}</span>
    </li>)}
  </ul>
}
