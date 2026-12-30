import { useEffect, useState } from 'react'
import { errorMessage } from './api.ts'

export type Resource<T> = { kind: 'loading' } | { kind: 'error'; message: string } | { kind: 'ready'; value: T }

export function useResource<T>(load: (signal: AbortSignal) => Promise<T>) {
  const [attempt, setAttempt] = useState(0)
  const [result, setResult] = useState<{ load: typeof load; attempt: number; state: Resource<T> }>()

  useEffect(() => {
    const controller = new AbortController()
    const update = (state: Resource<T>) => {
      if (!controller.signal.aborted) setResult({ load, attempt, state })
    }
    void load(controller.signal).then(value => update({ kind: 'ready', value }), error => {
      update({ kind: 'error', message: errorMessage(error) })
    })
    return () => controller.abort()
  }, [load, attempt])

  const resource: Resource<T> = result?.load === load && result.attempt === attempt
    ? result.state
    : { kind: 'loading' }
  return { resource, refresh: () => setAttempt(previous => previous + 1) }
}
