import { useCallback, useLayoutEffect, useMemo, useRef } from 'react'
import type { KeyboardEvent, PointerEvent } from 'react'
import { t } from '../lang/index.ts'
import { cellNearLocalPoint, gridSize, keyboardCell, maxZoom } from './grid.ts'
import type { MapCell, MapGrid } from './grid.ts'
import { paintGeometry } from './geometry-overlay.ts'
import type { MapBounds, MapGeometry } from './geometry-overlay.ts'
import { basemapOpacity, blockSize, drawRaster, mapBackground, rasterCanvas } from './rasters.ts'
import type { ColourRaster } from './rasters.ts'

interface Props {
  grid: MapGrid
  groundRaster: ColourRaster | null
  fieldRaster: ColourRaster | null
  basemapRaster: ColourRaster | null
  exclusions: ColourRaster | null
  selectedCell: MapCell | null
  onSelectCell: (cell: MapCell, byKey?: boolean) => void
  geometry?: MapGeometry
  cropPreview?: MapBounds | null
  onBlock: (block: number, finest: number) => void
}

export function PlanCanvas({ grid, groundRaster, fieldRaster, basemapRaster, exclusions, selectedCell, onSelectCell, geometry, cropPreview, onBlock }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const view = useRef({ x: 0, y: 0, zoom: 1 })
  const gesture = useRef<{ id: number; x: number; y: number; dragged: boolean } | null>(null)
  const ground = useMemo(() => rasterCanvas(groundRaster), [groundRaster])
  const field = useMemo(() => rasterCanvas(fieldRaster), [fieldRaster])
  const basemap = useMemo(() => rasterCanvas(basemapRaster), [basemapRaster])
  const exclusionOverlay = useMemo(() => rasterCanvas(exclusions), [exclusions])
  const extent = gridSize(grid)

  const placement = useCallback((width: number, height: number) => {
    const { x, y, zoom } = view.current
    const metresToPixels = 0.88 * Math.min(width / extent.width, height / extent.height) * zoom
    const mapWidth = extent.width * metresToPixels
    const mapHeight = extent.height * metresToPixels
    return { metresToPixels, mapWidth, mapHeight, left: (width - mapWidth) / 2 + x, top: (height - mapHeight) / 2 + y }
  }, [extent.height, extent.width])

  const draw = useCallback(() => {
    const element = canvas.current
    if (!element || !element.clientWidth || !element.clientHeight) return
    const ratio = Math.min(2, window.devicePixelRatio || 1)
    const { clientWidth: width, clientHeight: height } = element
    const pixelWidth = Math.max(1, Math.round(width * ratio))
    const pixelHeight = Math.max(1, Math.round(height * ratio))
    if (element.width !== pixelWidth) element.width = pixelWidth
    if (element.height !== pixelHeight) element.height = pixelHeight
    const context = element.getContext('2d')
    if (!context) return
    context.setTransform(ratio, 0, 0, ratio, 0, 0)
    context.fillStyle = mapBackground
    context.fillRect(0, 0, width, height)
    const { left, top, mapWidth, mapHeight, metresToPixels } = placement(width, height)
    const [wide, high] = [mapWidth * ratio, mapHeight * ratio]
    const closest = maxZoom / view.current.zoom
    onBlock(blockSize(grid, [wide, high]), blockSize(grid, [wide * closest, high * closest]))
    const place = [left, top, mapWidth, mapHeight] as const
    context.strokeStyle = '#819198'
    context.lineWidth = 1
    context.strokeRect(left, top, mapWidth, mapHeight)
    context.imageSmoothingEnabled = true
    drawRaster(context, ground, groundRaster, place)
    if (basemap) {
      context.globalAlpha = basemapOpacity
      context.drawImage(basemap, left, top, mapWidth, mapHeight)
      context.globalAlpha = 1
    }
    context.imageSmoothingEnabled = false
    drawRaster(context, field, fieldRaster, place)
    drawRaster(context, exclusionOverlay, exclusions, place)
    if (geometry || cropPreview) paintGeometry(context, geometry, cropPreview, (x, y) => [
      left + (x - grid.west) * metresToPixels,
      top + mapHeight - (y - grid.south) * metresToPixels,
    ])
    if (selectedCell) {
      const x = left + (selectedCell.column + 0.5) * grid.cellWidth * metresToPixels
      const y = top + (selectedCell.row + 0.5) * grid.cellHeight * metresToPixels
      context.beginPath()
      context.arc(x, y, 6, 0, 2 * Math.PI)
      context.fillStyle = '#142027'
      context.fill()
      context.strokeStyle = '#fff'
      context.lineWidth = 2
      context.stroke()
      context.beginPath()
      context.arc(x, y, 2, 0, 2 * Math.PI)
      context.fillStyle = '#f2cb70'
      context.fill()
    }
  }, [basemap, cropPreview, exclusionOverlay, exclusions, field, fieldRaster, geometry, grid, ground, groundRaster, onBlock, placement, selectedCell])

  const zoom = useCallback((delta: number) => {
    view.current.zoom = Math.max(0.65, Math.min(maxZoom, view.current.zoom * Math.exp(-delta * 0.0015)))
    draw()
  }, [draw])

  useLayoutEffect(() => {
    const element = canvas.current
    if (!element) return
    const observer = new ResizeObserver(draw)
    observer.observe(element)
    function wheel(event: WheelEvent) {
      event.preventDefault()
      zoom(event.deltaY)
    }
    element.addEventListener('wheel', wheel, { passive: false })
    draw()
    return () => {
      observer.disconnect()
      element.removeEventListener('wheel', wheel)
    }
  }, [draw, zoom])

  function pointerDown(event: PointerEvent<HTMLCanvasElement>) {
    if (event.button !== 0 || !event.isPrimary) return
    gesture.current = { id: event.pointerId, x: event.clientX, y: event.clientY, dragged: false }
    event.currentTarget.focus({ preventScroll: true })
    event.currentTarget.setPointerCapture(event.pointerId)
  }

  function pointerMove(event: PointerEvent<HTMLCanvasElement>) {
    const active = gesture.current
    if (!active || active.id !== event.pointerId) return
    const dx = event.clientX - active.x
    const dy = event.clientY - active.y
    if (!active.dragged && Math.hypot(dx, dy) < 4) return
    active.dragged = true
    active.x = event.clientX
    active.y = event.clientY
    view.current.x += dx
    view.current.y += dy
    draw()
  }

  function pointerUp(event: PointerEvent<HTMLCanvasElement>) {
    const active = gesture.current
    if (!active || active.id !== event.pointerId) return
    gesture.current = null
    if (active.dragged) return
    const host = event.currentTarget.getBoundingClientRect()
    const { left, top, metresToPixels } = placement(host.width, host.height)
    const x = (event.clientX - host.left - left) / metresToPixels
    const y = extent.height - (event.clientY - host.top - top) / metresToPixels
    const cell = cellNearLocalPoint(grid, x, y)
    if (cell) onSelectCell(cell)
  }

  function keyDown(event: KeyboardEvent<HTMLCanvasElement>) {
    const cell = keyboardCell(grid, selectedCell, event.key)
    if (cell) onSelectCell(cell, true)
    else if (event.key === '+' || event.key === '=') zoom(-120)
    else if (event.key === '-') zoom(120)
    else if (event.key === 'Home') {
      view.current = { x: 0, y: 0, zoom: 1 }
      draw()
    } else return
    event.preventDefault()
  }

  return <canvas className="studio-map-surface" data-renderer="canvas" aria-label={t().map.planCanvas}
    ref={canvas} tabIndex={0} onPointerDown={pointerDown} onPointerMove={pointerMove} onPointerUp={pointerUp}
    onPointerCancel={() => { gesture.current = null }} onKeyDown={keyDown} />
}
