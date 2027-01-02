import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { Scene, SceneContent, SceneView } from './giro-scene.ts'
import type { FieldKind, MapCell, MapGrid, MapMode, Samples } from './grid.ts'
import type { MapBounds, MapGeometry } from './geometry-overlay.ts'
import { fieldRaster, terrainRaster } from './rasters.ts'
import type { ColourRaster } from './rasters.ts'
import { exclusionRaster } from './exclusions.ts'
import type { MapApplicability } from './exclusions.ts'
import { BasemapControl } from './BasemapControl.tsx'
import { MapLegend } from './MapLegend.tsx'
import { PlanCanvas } from './PlanCanvas.tsx'
import './studio-map.css'

export type { MapCell, MapGrid, MapMode } from './grid.ts'
export type { MapBounds, MapGeometry } from './geometry-overlay.ts'

export interface StudioMapProps {
  grid: MapGrid
  terrain: Samples | null
  field: Samples | null
  wetMask?: Uint8Array | null
  cellStates?: Uint8Array | null
  fieldKind?: FieldKind
  fieldLabel?: string
  fieldUnits?: string
  mode: MapMode
  selectedCell: MapCell | null
  /** byKey is true when an arrow key moved the selection. */
  onSelectCell: (cell: MapCell, byKey?: boolean) => void
  onEffectiveModeChange?: (mode: MapMode) => void
  geometry?: MapGeometry
  cropPreview?: MapBounds | null
  applicability?: MapApplicability
}

export function StudioMap(props: StudioMapProps) {
  const { columns, rows, west, south, cellWidth, cellHeight, crs } = props.grid
  const key = JSON.stringify([columns, rows, west, south, cellWidth, cellHeight, crs])
  const grid = useMemo(() => ({ columns, rows, west, south, cellWidth, cellHeight, crs }), [columns, rows, west, south, cellWidth, cellHeight, crs])
  return <MapScene key={key} {...props} grid={grid} />
}

function MapScene({
  grid, terrain, field, wetMask = null, cellStates, fieldKind = 'depth', fieldLabel, fieldUnits,
  mode, selectedCell, onSelectCell, onEffectiveModeChange, geometry, cropPreview, applicability,
}: StudioMapProps) {
  const [status, setStatus] = useState<'loading' | 'ready' | 'unavailable'>('loading')
  const [paintedContent, setPaintedContent] = useState<SceneContent | null>(null)
  const [basemap, setBasemap] = useState<ColourRaster | null>(null)
  const groundRaster = useMemo(() => terrainRaster(grid, terrain), [grid, terrain])
  const resultRaster = useMemo(() => fieldRaster(grid, field, wetMask, fieldKind, undefined, cellStates),
    [grid, field, wetMask, fieldKind, cellStates])
  const excluded = applicability?.kind === 'registered' ? applicability.excluded : null
  const exclusions = useMemo(() => excluded ? exclusionRaster(grid, excluded) : null, [grid, excluded])
  const host = useRef<HTMLDivElement>(null)
  const marker = useRef<HTMLDivElement>(null)
  const annotations = useRef<HTMLCanvasElement>(null)
  const scene = useRef<Scene | null>(null)
  const sceneMode = groundRaster ? mode : 'plan'
  const content = useMemo<SceneContent>(() => ({
    mode: sceneMode, fieldRaster: resultRaster, basemapRaster: mode === 'plan' ? basemap : null,
  }), [sceneMode, resultRaster, mode, basemap])
  const view = useMemo<SceneView>(() => ({ content, selectedCell, geometry, cropPreview }), [content, selectedCell, geometry, cropPreview])
  const currentView = useRef(view)
  const select = useRef(onSelectCell)
  const ready = status === 'ready'
  const painted = status === 'unavailable' || (ready && paintedContent === content)
  const effectiveMode = ready && paintedContent ? paintedContent.mode : 'plan'

  useEffect(() => { onEffectiveModeChange?.(effectiveMode) }, [effectiveMode, onEffectiveModeChange])

  useLayoutEffect(() => {
    currentView.current = view
    select.current = onSelectCell
    scene.current?.update(view)
  }, [onSelectCell, view])

  useEffect(() => {
    let active = true
    const element = host.current
    const dot = marker.current
    const overlay = annotations.current
    if (!element || !dot || !overlay) return
    setStatus('loading')
    setPaintedContent(null)
    function unavailable() {
      if (!active) return
      scene.current?.dispose()
      scene.current = null
      setStatus('unavailable')
    }
    void import('./giro-scene.ts').then(async ({ createScene }) => {
      if (!active) return
      const created = createScene(element, dot, { grid, ground: terrain, groundRaster, exclusions, overlay }, currentView.current,
        (cell, byKey) => select.current(cell, byKey), setPaintedContent, unavailable)
      scene.current = created
      await created.ready
      if (active && scene.current === created) setStatus('ready')
    }).catch(unavailable)
    return () => {
      active = false
      scene.current?.dispose()
      scene.current = null
    }
  }, [grid, terrain, groundRaster, exclusions])

  const description = !painted ? 'Rendering map…' : mode === 'relief'
    ? !groundRaster ? 'Relief unavailable. This archive has no terrain elevations. Showing Plan.'
      : status === 'unavailable' ? 'Relief unavailable. This device could not render the terrain. Showing Plan.'
        : 'Relief · Terrain view · Vertical scale 1×'
    : status === 'unavailable' ? 'Plan · Local rendering' : null

  return (
    <div className="studio-map" data-product="F-STU-008" data-view={effectiveMode} data-painted={painted} aria-label="Study map">
      {!ready && <PlanCanvas grid={grid} groundRaster={groundRaster} fieldRaster={resultRaster}
        basemapRaster={content.basemapRaster} exclusions={exclusions} selectedCell={selectedCell} onSelectCell={onSelectCell}
        geometry={geometry} cropPreview={cropPreview} />}
      <div className="studio-map-giro" data-renderer={ready ? 'giro3d' : undefined} aria-hidden={!ready} inert={!ready}>
        <div className="studio-map-giro-target" ref={host} />
        <canvas className="studio-map-annotations" ref={annotations} hidden={!geometry && !cropPreview} aria-hidden />
        <div className="studio-map-pin" ref={marker} hidden aria-hidden />
      </div>
      {description && <span className="studio-map-view" role="status">{description}</span>}
      {mode === 'plan' && <span className="studio-map-north" aria-label="North is up">↑ N</span>}
      <MapLegend kind={field ? fieldKind : undefined} label={fieldLabel} units={fieldUnits}
        contourInterval={groundRaster?.contourInterval} applicability={applicability} />
      {mode === 'plan' && <BasemapControl grid={grid} onRaster={setBasemap} />}
    </div>
  )
}
