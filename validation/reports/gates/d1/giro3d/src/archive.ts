interface Bounds {
  xmin: number;
  xmax: number;
  ymin: number;
  ymax: number;
}

interface Manifest {
  grid: { nx: number; ny: number; dx: number; row: number; column: number };
  sourceGrid: { nx: number; ny: number; pas_m: number; crs: string; emprise_m: Bounds };
  timesSeconds: number[];
  archivedFiles: Record<string, { file: string }>;
}

export interface Cell { row: number; column: number }
export interface Point { easting: number; northing: number }
export interface Probe { label: string; cell: Cell }
export type SampleState = 'wet' | 'dry' | 'missing';
export const initialTime = 150;

export class Grid {
  readonly bounds: Bounds;
  readonly width: number;
  readonly height: number;
  readonly size: number;

  constructor(readonly manifest: Manifest) {
    const { grid, sourceGrid } = manifest;
    if (sourceGrid.crs !== 'EPSG:2154' || sourceGrid.pas_m !== grid.dx || grid.dx !== 5) {
      throw new Error('Unexpected Reyran grid reference');
    }
    this.width = grid.nx;
    this.height = grid.ny;
    this.size = grid.dx;
    const xmin = sourceGrid.emprise_m.xmin + grid.column * this.size;
    const ymin = sourceGrid.emprise_m.ymin + grid.row * this.size;
    this.bounds = { xmin, ymin, xmax: xmin + this.width * this.size, ymax: ymin + this.height * this.size };
  }

  cellAt(easting: number, northing: number): Cell | null {
    const { xmin, xmax, ymin, ymax } = this.bounds;
    if (!(easting >= xmin && easting < xmax && northing >= ymin && northing < ymax)) return null;
    return {
      column: this.manifest.grid.column + Math.floor((easting - xmin) / this.size),
      row: this.manifest.grid.row + Math.floor((northing - ymin) / this.size),
    };
  }

  centre(cell: Cell): Point {
    const { emprise_m } = this.manifest.sourceGrid;
    return {
      easting: emprise_m.xmin + (cell.column + 0.5) * this.size,
      northing: emprise_m.ymin + (cell.row + 0.5) * this.size,
    };
  }

  index(cell: Cell): number {
    const column = cell.column - this.manifest.grid.column;
    const row = cell.row - this.manifest.grid.row;
    return row * this.width + column;
  }
}

async function get(path: string, signal: AbortSignal) {
  const response = await fetch(`/${path}`, { signal });
  if (!response.ok) throw new Error(`Could not load ${path} (${response.status})`);
  return response;
}

async function raster(path: string, count: number, signal: AbortSignal) {
  const { body } = await get(path, signal);
  if (!body) throw new Error(`Archive response has no body: ${path}`);
  const buffer = await new Response(body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  if (buffer.byteLength !== count * 4) throw new Error(`Unexpected raster size: ${path}`);
  const view = new DataView(buffer);
  return Float32Array.from({ length: count }, (_, index) => view.getFloat32(index * 4, true));
}

interface ProbeFile {
  sondes: { x_m: number; y_m: number; colonne: number; ligne: number; nom: string }[];
}

export async function loadArchive(signal: AbortSignal) {
  const manifest: Manifest = await (await get('manifest.json', signal)).json();
  const grid = new Grid(manifest);
  const count = grid.width * grid.height;
  const read = (key: string) => {
    const entry = manifest.archivedFiles[key];
    if (!entry || !/^(?:terrain|\d+)\.f32\.gz$/.test(entry.file)) {
      throw new Error(`Invalid archive file entry: ${key}`);
    }
    return raster(entry.file, count, signal);
  };
  const [ground, probeFile, frames] = await Promise.all([
    read('terrain'),
    get('probes.json', signal).then(async response => await response.json() as ProbeFile),
    Promise.all(manifest.timesSeconds.map(async time => [time, await read(String(time))] as const)),
  ]);
  const names: Record<string, string> = { gorge: 'Gorge', confluence: 'Confluence', aval: 'Downstream' };
  const probes: Probe[] = probeFile.sondes.map(probe => {
    const cell = grid.cellAt(probe.x_m, probe.y_m);
    if (cell?.column !== probe.colonne || cell.row !== probe.ligne) {
      throw new Error(`Probe does not match the archive grid: ${probe.nom}`);
    }
    return { cell, label: names[probe.nom] ?? probe.nom };
  });
  if (!probes.length || !manifest.timesSeconds.includes(initialTime)) {
    throw new Error('Archive is incomplete');
  }
  return { grid, ground, frames: new Map(frames), times: manifest.timesSeconds, probes };
}

export type Archive = Awaited<ReturnType<typeof loadArchive>>;

export function sampleState(value: number | undefined): SampleState {
  if (value === undefined || !Number.isFinite(value) || value < 0) return 'missing';
  return value === 0 ? 'dry' : 'wet';
}
