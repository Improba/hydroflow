import Extent from '@giro3d/giro3d/core/geographic/Extent.js';
import type { GridExtent } from '@giro3d/giro3d/core/geographic/Extent.js';
import ImageSource, { ImageResult } from '@giro3d/giro3d/sources/ImageSource.js';
import { DataTexture, FloatType, LinearFilter, NearestFilter, RGFormat, RGBAFormat } from 'three';
import type { Texture } from 'three';
import { sampleState } from './archive';
import type { Grid } from './archive';

// Archive row zero is south, matching v=0 for unflipped data textures.
export class ArchiveImage extends ImageSource {
  private revision = 0;
  private texture: Texture;

  constructor(
    private readonly extent: Extent,
    private readonly grid: Grid,
    texture: Texture,
    elevation = false,
  ) {
    super({ is8bit: !elevation, flipY: false, synchronous: true, transparent: !elevation });
    this.texture = texture;
  }

  getCrs() { return this.extent.crs; }
  getExtent() { return this.extent; }

  adjustExtentAndPixelSize(request: Extent): GridExtent {
    return request.fitToGrid(this.extent, this.grid.width, this.grid.height);
  }

  getImages() {
    const texture = this.texture;
    const id = `archive-${this.revision}`;
    return [{ id, request: () => new ImageResult({ id, texture, extent: this.extent }) }];
  }

  replace(texture: Texture) {
    const previous = this.texture;
    this.texture = texture;
    this.revision++;
    this.update();
    previous.dispose();
  }

  dispose() {
    this.texture.dispose();
    super.dispose();
  }
}

export function elevationTexture(grid: Grid, values: Float32Array) {
  let min = Infinity;
  let max = -Infinity;
  const data = new Float32Array(values.length * 2);
  for (const [index, elevation] of values.entries()) {
    if (!Number.isFinite(elevation)) continue;
    data[2 * index] = elevation;
    data[2 * index + 1] = 1;
    min = Math.min(elevation, min);
    max = Math.max(elevation, max);
  }
  const texture = new DataTexture(data, grid.width, grid.height, RGFormat, FloatType);
  texture.minFilter = LinearFilter;
  texture.magFilter = LinearFilter;
  texture.needsUpdate = true;
  return { texture, minmax: { min, max } };
}

function rgba(grid: Grid, data: Uint8Array) {
  const texture = new DataTexture(data, grid.width, grid.height, RGBAFormat);
  texture.minFilter = NearestFilter;
  texture.magFilter = NearestFilter;
  texture.needsUpdate = true;
  return texture;
}

export function groundTexture(grid: Grid, values: Float32Array) {
  const { width, height, size } = grid;
  const data = new Uint8Array(values.length * 4);
  for (let row = 0; row < height; row++) {
    for (let column = 0; column < width; column++) {
      const index = row * width + column;
      const z = values[index]!;
      if (!Number.isFinite(z)) {
        data.set([41, 43, 45, 255], index * 4);
        continue;
      }
      const west = values[row * width + Math.max(0, column - 1)]!;
      const east = values[row * width + Math.min(width - 1, column + 1)]!;
      const south = values[Math.max(0, row - 1) * width + column]!;
      const north = values[Math.min(height - 1, row + 1) * width + column]!;
      const dx = (east - west) / (2 * size) || 0;
      const dy = (north - south) / (2 * size) || 0;
      const light = (0.50 * dx - 0.53 * dy + 0.69) / Math.hypot(dx, dy, 1);
      const tone = 13 + 36 * light + 0.15 * z;
      const color = [77 + tone, 81 + tone, 67 + tone, 255];
      data.set(color, index * 4);
    }
  }
  return rgba(grid, data);
}

export function depthColor(depth: number): readonly [number, number, number] {
  if (depth < 1) return [157, 237, 199];
  if (depth < 5) return [74, 213, 189];
  if (depth < 15) return [37, 163, 189];
  return [52, 110, 198];
}

export function depthTexture(grid: Grid, values: Float32Array) {
  const data = new Uint8Array(values.length * 4);
  for (const [index, depth] of values.entries()) {
    const state = sampleState(depth);
    if (state === 'wet') data.set([...depthColor(depth), 255], index * 4);
    if (state === 'missing') {
      const stripe = ((index % grid.width) + Math.floor(index / grid.width)) % 4 < 2;
      data.set(stripe ? [239, 177, 108, 255] : [106, 65, 50, 255], index * 4);
    }
  }
  return rgba(grid, data);
}
