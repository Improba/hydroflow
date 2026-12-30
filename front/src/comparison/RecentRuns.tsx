import { useCallback, useId } from 'react'
import { qualityLabels } from '../prepare/run-api.ts'
import { modelLabels } from '../runs.ts'
import type { listRuns } from '../runs.ts'
import { archive, archiveStudyName } from '../studio/api.ts'
import { Icon } from '../studio/Icon.tsx'
import { RunStatus } from '../studio/RunHistory.tsx'
import { useResource } from '../studio/useResource.ts'
import type { Pair } from './model.ts'

type Run = Awaited<ReturnType<typeof listRuns>>[number]
type Selection = Pair<string>

const recentLimit = 4
const runDate = new Intl.DateTimeFormat('en-GB', { dateStyle: 'medium', timeStyle: 'medium', timeZone: 'UTC' })

function RecentRun({ run, values, choose }: {
  run: Run; values: Selection; choose?: (index: number, id: string) => void
}) {
  const { run_id: id, queued_at: time } = run
  const description = useId()
  const load = useCallback(async (signal: AbortSignal) =>
    archiveStudyName(id) ?? (await archive(id, signal)).study.name, [id])
  const { resource } = useResource(load)
  const name = resource.kind === 'ready' ? resource.value : modelLabels[run.model]
  return <li className="comparison-recent-run" data-run-id={id}>
    <div className="comparison-recent-identity" id={description}><strong>{name}</strong><code>{id}</code></div>
    <div className="comparison-recent-meta">
      <RunStatus state={run.state} />
      {run.quality !== 'pending' && <span>{qualityLabels[run.quality]}</span>}
      <time dateTime={time}>{runDate.format(new Date(time))} UTC</time>
    </div>
    {choose && <div className="comparison-recent-actions">
      {(['A', 'B'] as const).map((side, index) => {
        const assigned = values[index] === id
        return <button className="button" type="button" key={side}
          aria-pressed={assigned} aria-describedby={description}
          disabled={values[1 - index] === id} onClick={() => choose(index, id)}>
          {assigned && <Icon name="check" />} Use as {side}
        </button>
      })}
    </div>}
  </li>
}

export function RecentRuns({ runs, values, choose, compared }: {
  runs: Run[]; values: Selection; choose: (index: number, id: string) => void; compared: boolean
}) {
  const recent = [...runs]
    .sort((a, b) => Date.parse(b.queued_at) - Date.parse(a.queued_at))
    .slice(0, recentLimit)
  return <details className="comparison-recent" open={!compared}>
    <summary>Recent saved runs</summary>
    {runs.length >= 2 && <p>Assign a run to A or B.{runs.length > recentLimit && ' Use the menus below for older runs.'}</p>}
    <ul className="comparison-recent-list" role="list" aria-label="Recent saved runs">
      {recent.map(run => <RecentRun key={run.run_id} run={run} values={values} choose={runs.length >= 2 ? choose : undefined} />)}
    </ul>
  </details>
}
