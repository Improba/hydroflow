import { useEffect, useRef, useState } from 'react'
import { exact, t } from '../lang/index.ts'
import { basemapRequest, fetchBasemap } from './basemap.ts'
import type { MapGrid } from './grid.ts'
import type { ColourRaster } from './rasters.ts'

interface Props {
  grid: MapGrid
  onRaster: (raster: ColourRaster | null) => void
}

export function BasemapControl({ grid, onRaster }: Props) {
  const [status, setStatus] = useState<'off' | 'loading' | 'on' | 'unavailable'>('off')
  const controller = useRef<AbortController | null>(null)
  const request = basemapRequest(grid)

  useEffect(() => () => {
    controller.current?.abort()
    onRaster(null)
  }, [onRaster])

  if (!request) return null

  function enable() {
    const active = new AbortController()
    controller.current = active
    setStatus('loading')
    const signal = AbortSignal.any([active.signal, AbortSignal.timeout(8000)])
    void fetchBasemap(grid, signal).then(raster => {
      if (active.signal.aborted) return
      onRaster(raster)
      setStatus('on')
    }).catch(() => {
      if (active.signal.aborted) return
      setStatus('unavailable')
    })
  }

  function disable() {
    controller.current?.abort()
    controller.current = null
    onRaster(null)
    setStatus('off')
  }

  const s = t().map.basemap
  return (
    <div className="studio-basemap" data-product="F-STU-010">
      {status === 'off' ? (
        <details>
          <summary>{s.off}</summary>
          <p>{s.notice}</p>
          <p className="studio-basemap-extent">{s.extent(request.searchParams.get('BBOX')?.split(',').map(value => exact(Number(value))).join(t().common.list) ?? '')}</p>
          <button type="button" onClick={enable}>{s.enable}</button>
        </details>
      ) : (
        <>
          <button type="button" onClick={disable}>{s.disable}</button>
          {status === 'loading' && <span role="status">{s.loading}</span>}
          {status === 'unavailable' && <span role="status">{s.unavailable}</span>}
          {status === 'on' && <span>{s.credit}</span>}
        </>
      )}
    </div>
  )
}
