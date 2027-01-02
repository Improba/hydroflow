import Instance from '@giro3d/giro3d/core/Instance.js'
import CoordinateSystem from '@giro3d/giro3d/core/geographic/CoordinateSystem.js'
import Extent from '@giro3d/giro3d/core/geographic/Extent.js'
import ColorLayer from '@giro3d/giro3d/core/layer/ColorLayer.js'
import ElevationLayer from '@giro3d/giro3d/core/layer/ElevationLayer.js'
import GiroMap from '@giro3d/giro3d/entities/Map.js'
import { LinearFilter, NearestFilter, OrthographicCamera, Plane, Raycaster, Vector2, Vector3, WebGLRenderer } from 'three'
import { cellAtLocalPoint, cellNearLocalPoint, gridSize, keyboardCell, maxZoom } from './grid.ts'
import type { MapCell, MapGrid, MapMode, Samples } from './grid.ts'
import { basemapOpacity, blockSize, elevationRange, mapBackground, maxDots, rasterSize, reduceGround } from './rasters.ts'
import type { ColourRaster } from './rasters.ts'
import { hatchScale } from './exclusions.ts'
import { basemapSize } from './basemap.ts'
import { navigation } from './giro-camera.ts'
import { colourTexture, elevationTexture, GridImage } from './giro-layers.ts'
import { paintGeometry } from './geometry-overlay.ts'
import type { MapBounds, MapGeometry } from './geometry-overlay.ts'

interface SceneInputs {
  grid: MapGrid
  ground: Samples | null
  overlay: HTMLCanvasElement
}

export interface SceneContent {
  groundRaster: ColourRaster | null
  fieldRaster: ColourRaster | null
  exclusions: ColourRaster | null
  basemapRaster: ColourRaster | null
  mode: MapMode
}

export interface SceneView {
  content: SceneContent
  selectedCell: MapCell | null
  geometry?: MapGeometry
  cropPreview?: MapBounds | null
  labels: Record<MapMode, string>
}

export function createScene(
  host: HTMLDivElement,
  marker: HTMLDivElement,
  { grid, ground, overlay }: SceneInputs,
  view: SceneView,
  onPick: (cell: MapCell, byKey?: boolean) => void,
  onPainted: (content: SceneContent) => void,
  onBlock: (block: number, finest: number) => void,
  onUnavailable: () => void,
) {
  const { width, height } = gridSize(grid)
  // Use a scene-relative origin even for large projected coordinates. No layer reprojects the study.
  const crs = CoordinateSystem.unknown
  const extent = new Extent(crs, 0, width, 0, height)
  const range = elevationRange(ground)
  const reliefHeight = range ? range.max - range.min : 0
  const span = Math.max(width, height, reliefHeight, 1)
  const camera = new OrthographicCamera(-1, 1, 1, -1, span / 10000, 10 * span)
  const canvas = document.createElement('canvas')
  const context = canvas.getContext('webgl2', { antialias: true })
  if (!context?.getExtension('EXT_color_buffer_float')) throw new Error('WebGL terrain rendering is unavailable.')
  const renderer = new WebGLRenderer({ canvas, context })
  const instance = new Instance({ target: host, crs, camera, renderer, backgroundColor: mapBackground })
  // The orthographic Plan projects the same mesh straight down. Keeping it registered in both views
  // avoids a stale flat CPU raycast mesh when the Relief camera first tilts.
  const terrain = { enabled: Boolean(range), segments: 128, stitching: true, skirts: { enabled: false, depth: 0 } }
  const map = new GiroMap({ extent, terrain, maxSubdivisionLevel: 2, lighting: false })
  const maxTextureSize = Math.min(2048, instance.renderer.capabilities.maxTextureSize)
  const heights = reduceGround(grid, ground, blockSize(grid, [Infinity, Infinity], maxTextureSize))
  const limit = Math.min(maxDots, instance.renderer.capabilities.maxTextureSize)
  const detail = rasterSize(grid, limit)
  const hatch = hatchScale(grid)
  const elevation = heights.ground && range ? new ElevationLayer({
    name: 'Archived terrain elevation',
    source: new GridImage(extent, elevationTexture(heights.grid, heights.ground, range.min, maxTextureSize), { elevation: true }),
    minmax: { min: 0, max: reliefHeight },
  }) : null
  const landSource = new GridImage(extent, colourTexture(view.content.groundRaster, true), { size: detail })
  const basemapSource = new GridImage(extent, colourTexture(view.content.basemapRaster, true), { size: basemapSize(grid) })
  const fieldSource = new GridImage(extent, colourTexture(view.content.fieldRaster, false), { size: detail })
  const exclusionSource = new GridImage(extent, colourTexture(view.content.exclusions, false),
    { size: { width: detail.width * hatch, height: detail.height * hatch } })
  const basemapLayer = new ColorLayer({
    name: 'Plan IGN', source: basemapSource, opacity: basemapOpacity, minFilter: LinearFilter, magFilter: LinearFilter,
  })
  basemapLayer.visible = Boolean(view.content.basemapRaster)
  const layers = [
    ...(elevation ? [elevation] : []),
    new ColorLayer({ name: 'Terrain hillshade', source: landSource, minFilter: LinearFilter, magFilter: LinearFilter }),
    basemapLayer,
    new ColorLayer({ name: 'Archived field', source: fieldSource, minFilter: NearestFilter, magFilter: NearestFilter }),
    new ColorLayer({ name: 'Registered exclusions', source: exclusionSource, minFilter: NearestFilter, magFilter: NearestFilter }),
  ]
  const nav = navigation(instance, host, width, height, reliefHeight)
  const listeners = new AbortController()
  const listen = { signal: listeners.signal }
  const editor = instance.domElement
  const ray = new Raycaster()
  const plane = new Plane(new Vector3(0, 0, 1), 0)
  const intersection = new Vector3()
  const markerPosition = new Vector3()
  const geometryPosition = new Vector3()
  const pointer = new Vector2()
  let disposed = false
  let added = false
  let mode = view.content.mode
  let renderedMode: MapMode | null = null
  let painted: SceneContent | null = null
  let selectedCell = view.selectedCell
  let resolveFirst: () => void
  const firstRender = new Promise<void>(resolve => { resolveFirst = resolve })
  const render = () => instance.notifyChange(map)

  editor.tabIndex = 0
  editor.style.touchAction = 'none'
  editor.addEventListener('webglcontextlost', onUnavailable, listen)

  function setMode(next: MapMode) {
    mode = next
    editor.setAttribute('aria-label', view.labels[mode])
    renderedMode = null
    marker.hidden = true
    nav.fit(mode)
    render()
  }

  function pick(x: number, y: number) {
    if (mode === 'plan') {
      pointer.set(2 * x / editor.clientWidth - 1, 1 - 2 * y / editor.clientHeight)
      ray.setFromCamera(pointer, camera)
      const point = ray.ray.intersectPlane(plane, intersection)
      return point ? cellNearLocalPoint(grid, point.x, point.y) : null
    }
    pointer.set(x, y)
    const [result] = instance.pickObjectsAt(pointer, { where: [map], gpuPicking: false, limit: 1 })
    return result ? cellAtLocalPoint(grid, result.point.x, result.point.y) : null
  }

  function reportPainted() {
    if (!added || painted === view.content) return
    let complete = true
    let visibleTile = false
    map.traverseTiles(tile => {
      if (!tile.visible || !tile.material.visible) return
      visibleTile = true
      complete &&= layers.every(layer => !layer.visible || layer.isLoaded(tile.id))
    })
    if (complete && (visibleTile || painted)) {
      painted = view.content
      resolveFirst()
      onPainted(painted)
    }
  }

  function afterRender() {
    reportPainted()
    renderedMode = mode
    onBlock(blockSize(grid, nav.pixels(), limit), blockSize(grid, nav.pixels(maxZoom), limit))
    paintAnnotations()
    marker.hidden = true
    if (!selectedCell || !added) return
    const x = (selectedCell.column + 0.5) * grid.cellWidth
    const y = (grid.rows - selectedCell.row - 0.5) * grid.cellHeight
    const archived = ground?.[selectedCell.index]
    const height = range && archived !== undefined && Number.isFinite(archived) ? archived - range.min : 0
    const z = mode === 'plan' ? 0 : (map.getElevationFast(x, y)?.elevation ?? height)
    const point = markerPosition.set(x, y, z).project(camera)
    if (Math.abs(point.x) > 1 || Math.abs(point.y) > 1 || Math.abs(point.z) > 1) return
    marker.style.left = `${(point.x + 1) * editor.clientWidth / 2}px`
    marker.style.top = `${(1 - point.y) * editor.clientHeight / 2}px`
    marker.dataset.cellIndex = String(selectedCell.index)
    marker.hidden = false
  }

  function paintAnnotations() {
    const { geometry, cropPreview } = view
    if (!added || (!geometry && !cropPreview)) return
    const { clientWidth, clientHeight } = editor
    const ratio = Math.min(2, window.devicePixelRatio || 1)
    const widthPx = Math.max(1, Math.round(clientWidth * ratio))
    const heightPx = Math.max(1, Math.round(clientHeight * ratio))
    if (overlay.width !== widthPx) overlay.width = widthPx
    if (overlay.height !== heightPx) overlay.height = heightPx
    const context = overlay.getContext('2d')
    if (!context) return
    context.setTransform(ratio, 0, 0, ratio, 0, 0)
    context.clearRect(0, 0, clientWidth, clientHeight)
    paintGeometry(context, geometry, cropPreview, (easting, northing) => {
      const x = easting - grid.west
      const y = northing - grid.south
      const column = Math.max(0, Math.min(grid.columns - 1, Math.floor(x / grid.cellWidth)))
      const row = Math.max(0, Math.min(grid.rows - 1, Math.floor((height - y) / grid.cellHeight)))
      const archived = ground?.[row * grid.columns + column]
      const heightAtCell = range && archived !== undefined && Number.isFinite(archived) ? archived - range.min : 0
      const z = mode === 'plan' ? 0 : (map.getElevationFast(x, y)?.elevation ?? heightAtCell)
      const point = geometryPosition.set(x, y, z).project(camera)
      return [(point.x + 1) * clientWidth / 2, (1 - point.y) * clientHeight / 2]
    }, mode === 'plan' ? 1 : 24)
  }

  let gesture: { id: number; x: number; y: number; dragged: boolean } | null = null
  editor.addEventListener('pointerdown', event => {
    if (!event.isPrimary || event.button !== 0) return
    gesture = { id: event.pointerId, x: event.clientX, y: event.clientY, dragged: false }
    editor.focus({ preventScroll: true })
    if (mode === 'plan') editor.setPointerCapture(event.pointerId)
  }, listen)
  editor.addEventListener('pointermove', event => {
    if (gesture?.id !== event.pointerId) return
    const dx = event.clientX - gesture.x
    const dy = event.clientY - gesture.y
    if (!gesture.dragged && Math.hypot(dx, dy) < 4) return
    gesture.dragged = true
    nav.pan(dx, dy)
    gesture.x = event.clientX
    gesture.y = event.clientY
  }, listen)
  editor.addEventListener('pointercancel', () => { gesture = null }, listen)
  editor.addEventListener('pointerup', event => {
    if (gesture?.id !== event.pointerId) return
    const { dragged } = gesture
    gesture = null
    if (dragged || !added || renderedMode !== mode) return
    const bounds = editor.getBoundingClientRect()
    const cell = pick(event.clientX - bounds.left, event.clientY - bounds.top)
    if (cell) onPick(cell)
  }, listen)
  editor.addEventListener('wheel', event => {
    if (mode !== 'plan') return
    event.preventDefault()
    nav.zoom(event.deltaY)
  }, { ...listen, passive: false })
  editor.addEventListener('keydown', event => {
    const cell = keyboardCell(grid, selectedCell, event.key)
    if (cell) onPick(cell, true)
    else if (event.key === 'Home') nav.fit()
    else if (mode === 'plan' && (event.key === '+' || event.key === '=')) nav.zoom(-120)
    else if (mode === 'plan' && event.key === '-') nav.zoom(120)
    else return
    event.preventDefault()
  }, listen)

  instance.addEventListener('after-render', afterRender)
  setMode(mode)
  const attached = new Set<typeof layers[number]>()
  const registration = (async () => {
    await instance.add(map)
    if (disposed) return
    for (const layer of layers) {
      attached.add(layer)
      await map.addLayer(layer)
      if (disposed) return
    }
    added = true
    render()
  })()
  let timeout: ReturnType<typeof setTimeout>
  const deadline = new Promise<never>((_, reject) => {
    timeout = setTimeout(() => reject(new Error('Giro3D did not finish drawing the local map.')), 12000)
  })
  const ready = Promise.race([registration.then(() => firstRender), deadline]).finally(() => clearTimeout(timeout))

  return {
    ready,
    update(next: SceneView) {
      const previous = view.content
      const { content } = next
      view = next
      editor.setAttribute('aria-label', view.labels[mode])
      // Queue one frame before changing sources, which can otherwise trigger an immediate draw.
      render()
      if (content.groundRaster !== previous.groundRaster) landSource.replace(colourTexture(content.groundRaster, true))
      if (content.fieldRaster !== previous.fieldRaster) fieldSource.replace(colourTexture(content.fieldRaster, false))
      if (content.exclusions !== previous.exclusions) exclusionSource.replace(colourTexture(content.exclusions, false))
      if (content.basemapRaster !== previous.basemapRaster) {
        basemapSource.replace(colourTexture(content.basemapRaster, true))
        basemapLayer.visible = Boolean(content.basemapRaster)
      }
      if (content.mode !== mode) setMode(content.mode)
      if (next.selectedCell?.index !== selectedCell?.index) marker.hidden = true
      selectedCell = next.selectedCell
    },
    dispose() {
      if (disposed) return
      disposed = true
      resolveFirst()
      listeners.abort()
      instance.removeEventListener('after-render', afterRender)
      nav.dispose()
      const release = () => {
        instance.dispose()
        renderer.forceContextLoss()
        for (const layer of layers) if (!attached.has(layer)) layer.dispose()
      }
      if (added) release()
      else void registration.then(release, release)
    },
  }
}

export type Scene = ReturnType<typeof createScene>
