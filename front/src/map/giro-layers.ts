import Extent from '@giro3d/giro3d/core/geographic/Extent.js'
import type { GridExtent } from '@giro3d/giro3d/core/geographic/Extent.js'
import ImageSource, { ImageResult } from '@giro3d/giro3d/sources/ImageSource.js'
import { DataTexture, FloatType, LinearFilter, NearestFilter, RGFormat, RGBAFormat } from 'three'
import type { MapGrid, Samples } from './grid.ts'
import { rasterSize } from './rasters.ts'
import type { ColourRaster } from './rasters.ts'

interface RasterSize { width: number; height: number }

export class GridImage extends ImageSource {
  private revision = 0
  private readonly size: RasterSize

  constructor(
    private readonly extent: Extent,
    private texture: DataTexture,
    { elevation = false, size = texture.image as RasterSize }: { elevation?: boolean; size?: RasterSize } = {},
  ) {
    super({ is8bit: !elevation, flipY: false, synchronous: true, transparent: !elevation })
    // Giro3D keeps each tile's render-target dimensions when the source changes.
    this.size = size
  }

  getCrs() { return this.extent.crs }
  getExtent() { return this.extent }

  adjustExtentAndPixelSize(request: Extent): GridExtent {
    // A tile over much of a large grid is small on the screen. Closer ones have a pixel per cell.
    const [part, whole] = [request.dimensions(), this.extent.dimensions()]
    const pixels = Math.max(part.x / whole.x * this.size.width, part.y / whole.y * this.size.height)
    const scale = Math.min(1, 2048 / pixels)
    return request.fitToGrid(this.extent, Math.round(this.size.width * scale), Math.round(this.size.height * scale))
  }

  getImages() {
    const texture = this.texture
    const id = `grid-${this.revision}`
    const { west, north } = this.extent
    const { x, y } = this.extent.dimensions()
    const [width, height] = (texture.userData.cover ?? [1, 1]) as readonly [number, number]
    const extent = new Extent(this.extent.crs, west, west + x / width, north - y / height, north)
    return [{ id, request: () => new ImageResult({ id, texture, extent }) }]
  }

  replace(texture: DataTexture) {
    const previous = this.texture
    this.texture = texture
    this.revision++
    this.update()
    previous.dispose()
  }

  dispose() {
    this.texture.dispose()
    super.dispose()
  }
}

export function colourTexture(raster: ColourRaster | null, smooth: boolean) {
  const width = raster?.width ?? 1
  const height = raster?.height ?? 1
  const data = new Uint8Array(width * height * 4)
  // The archive and canvas are north-first; unflipped texture v=0 is south.
  if (raster) {
    const stride = width * 4
    for (let row = 0; row < height; row++) {
      data.set(raster.pixels.subarray(row * stride, (row + 1) * stride), (height - 1 - row) * stride)
    }
  }
  const texture = new DataTexture(data, width, height, RGBAFormat)
  texture.minFilter = texture.magFilter = smooth ? LinearFilter : NearestFilter
  texture.userData.cover = raster?.cover
  texture.needsUpdate = true
  return texture
}

export function elevationTexture(grid: MapGrid, values: Samples, minimum: number, limit: number) {
  const { width, height } = rasterSize(grid, limit)
  const data = new Float32Array(width * height * 2)
  for (let y = 0; y < height; y++) {
    const row = Math.floor((height - y - 0.5) * grid.rows / height)
    for (let x = 0; x < width; x++) {
      const column = Math.floor((x + 0.5) * grid.columns / width)
      const elevation = values[row * grid.columns + column] ?? NaN
      if (!Number.isFinite(elevation)) continue
      const index = y * width + x
      data[2 * index] = elevation - minimum
      data[2 * index + 1] = 1
    }
  }
  const texture = new DataTexture(data, width, height, RGFormat, FloatType)
  texture.minFilter = texture.magFilter = LinearFilter
  texture.userData.cover = grid.cover
  texture.needsUpdate = true
  return texture
}
