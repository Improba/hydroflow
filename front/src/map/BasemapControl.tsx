import { useEffect, useRef, useState } from 'react'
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

  return (
    <div className="studio-basemap" data-product="F-STU-010">
      {status === 'off' ? (
        <details>
          <summary>Basemap off</summary>
          <p>Enabling Plan IGN sends the study extent in Lambert-93 to IGN Géoplateforme.</p>
          <p className="studio-basemap-extent">{request.searchParams.get('BBOX')?.split(',').join(', ')} m (west, south, east, north)</p>
          <button type="button" onClick={enable}>Enable Plan IGN</button>
        </details>
      ) : (
        <>
          <button type="button" onClick={disable}>Disable basemap</button>
          {status === 'loading' && <span role="status">Loading Plan IGN</span>}
          {status === 'unavailable' && <span role="status">Plan IGN unavailable. Local map is available.</span>}
          {status === 'on' && <span>Plan IGN © IGN · Open Licence 2.0</span>}
        </>
      )}
    </div>
  )
}
