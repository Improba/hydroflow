import { gridSize } from './grid.ts'
import type { MapGrid } from './grid.ts'
import type { ColourRaster } from './rasters.ts'

export const ignEndpoint = 'https://data.geopf.fr/wms-r'

export function basemapSize(grid: MapGrid) {
  const { width, height } = gridSize(grid)
  const scale = 1024 / Math.max(width, height)
  return { width: Math.max(1, Math.round(width * scale)), height: Math.max(1, Math.round(height * scale)) }
}

export function basemapRequest(grid: MapGrid): URL | null {
  const { width, height } = gridSize(grid)
  const bounds = [grid.west, grid.south, grid.west + width, grid.south + height]
  if (grid.crs !== 'EPSG:2154' || !(width > 0 && height > 0) || !bounds.every(Number.isFinite)) return null
  const pixels = basemapSize(grid)
  const request = new URL(ignEndpoint)
  request.search = new URLSearchParams({
    SERVICE: 'WMS', VERSION: '1.3.0', REQUEST: 'GetMap',
    LAYERS: 'GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2', STYLES: 'normal',
    CRS: grid.crs, BBOX: bounds.join(','), FORMAT: 'image/png',
    WIDTH: String(pixels.width), HEIGHT: String(pixels.height),
  }).toString()
  return request
}

export async function fetchBasemap(grid: MapGrid, signal: AbortSignal): Promise<ColourRaster> {
  const request = basemapRequest(grid)
  if (!request) throw new Error('Plan IGN requires a Lambert-93 study.')
  const response = await fetch(request, { signal, credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer' })
  if (!response.ok || response.headers.get('content-type')?.split(';')[0] !== 'image/png') {
    throw new Error('Plan IGN did not return a map image.')
  }
  const image = await createImageBitmap(await response.blob())
  try {
    signal.throwIfAborted()
    const width = Number(request.searchParams.get('WIDTH'))
    const height = Number(request.searchParams.get('HEIGHT'))
    if (image.width !== width || image.height !== height) throw new Error('Plan IGN returned unexpected map dimensions.')
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const context = canvas.getContext('2d')
    if (!context) throw new Error('The local map could not display Plan IGN.')
    context.drawImage(image, 0, 0)
    return { width, height, pixels: context.getImageData(0, 0, width, height).data }
  } finally {
    image.close()
  }
}
