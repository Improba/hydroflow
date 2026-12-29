import Instance from '@giro3d/giro3d/core/Instance.js';
import CoordinateSystem from '@giro3d/giro3d/core/geographic/CoordinateSystem.js';
import Coordinates from '@giro3d/giro3d/core/geographic/Coordinates.js';
import Extent from '@giro3d/giro3d/core/geographic/Extent.js';
import ColorLayer from '@giro3d/giro3d/core/layer/ColorLayer.js';
import ElevationLayer from '@giro3d/giro3d/core/layer/ElevationLayer.js';
import GiroMap from '@giro3d/giro3d/entities/Map.js';
import { NearestFilter, OrthographicCamera, Vector2, Vector3 } from 'three';
import type { Archive, Cell } from './archive';
import { navigation } from './camera';
import type { Mode } from './camera';
import { ArchiveImage, depthTexture, elevationTexture, groundTexture } from './layers';

const crs = CoordinateSystem.register('EPSG:2154', `
PROJCS["RGF93 v1 / Lambert-93",
  GEOGCS["RGF93 v1", DATUM["Reseau_Geodesique_Francais_1993_v1",
    SPHEROID["GRS 1980",6378137,298.257222101], TOWGS84[0,0,0,0,0,0,0]],
    PRIMEM["Greenwich",0], UNIT["degree",0.0174532925199433], AUTHORITY["EPSG","4171"]],
  PROJECTION["Lambert_Conformal_Conic_2SP"], PARAMETER["latitude_of_origin",46.5],
  PARAMETER["central_meridian",3], PARAMETER["standard_parallel_1",49],
  PARAMETER["standard_parallel_2",44], PARAMETER["false_easting",700000],
  PARAMETER["false_northing",6600000], UNIT["metre",1], AXIS["Easting",EAST],
  AXIS["Northing",NORTH], AUTHORITY["EPSG","2154"]]`, { throwIfFailedToRegisterWithProj: true });

export function createScene(
  host: HTMLDivElement,
  marker: HTMLDivElement,
  compass: HTMLElement,
  scale: HTMLElement,
  archive: Archive,
  initial: { cell: Cell; time: number; mode: Mode },
  onPick: (cell: Cell) => void,
) {
  const { grid, ground, frames } = archive;
  const extent = new Extent(crs, grid.bounds.xmin, grid.bounds.xmax, grid.bounds.ymin, grid.bounds.ymax);
  const camera = new OrthographicCamera(-1, 1, 1, -1, 1, 10000);
  const instance = new Instance({ target: host, crs, camera, backgroundColor: '#222822' });
  const terrain = { enabled: false, segments: 128, stitching: true, skirts: { enabled: false, depth: 0 } };
  const map = new GiroMap({ extent, terrain, maxSubdivisionLevel: 2, lighting: false });
  const elevations = elevationTexture(grid, ground);
  const heightSource = new ArchiveImage(extent, grid, elevations.texture, true);
  const heightLayer = new ElevationLayer({
    name: 'IGN LiDAR HD elevation', source: heightSource, minmax: elevations.minmax,
  });
  const landLayer = new ColorLayer({
    name: 'Terrain hillshade', source: new ArchiveImage(extent, grid, groundTexture(grid, ground)),
    minFilter: NearestFilter, magFilter: NearestFilter, preloadImages: false,
  });
  const depthSource = new ArchiveImage(extent, grid, depthTexture(grid, frames.get(initial.time)!));
  const depthLayer = new ColorLayer({
    name: 'Archived water depth', source: depthSource,
    minFilter: NearestFilter, magFilter: NearestFilter, preloadImages: false,
  });
  const nav = navigation(instance, host, grid, elevations.minmax.min, elevations.minmax.max);
  const listeners = new AbortController();
  let { mode, time, cell } = initial;
  let disposed = false;
  let added = false;
  let renders = 0;
  let renderInfo = { ...instance.renderer.info.render };
  let resolveFirst: () => void;
  const firstRender = new Promise<void>(resolve => { resolveFirst = resolve; });
  const editor = instance.domElement;
  editor.setAttribute('aria-label', 'Interactive Reyran depth map');
  editor.style.touchAction = 'none';
  editor.tabIndex = 0;

  function project(easting: number, northing: number, elevation: number) {
    const point = new Vector3(easting, northing, elevation).project(camera);
    const width = editor.clientWidth;
    const height = editor.clientHeight;
    return { x: (point.x + 1) * width / 2, y: (1 - point.y) * height / 2, z: point.z };
  }

  function pick(x: number, y: number, gpu = false) {
    const [result] = instance.pickObjectsAt(new Vector2(x, y), { where: [map], gpuPicking: gpu, limit: 1 });
    if (!result) return null;
    return {
      easting: result.point.x, northing: result.point.y, elevation: result.point.z,
      cell: grid.cellAt(result.point.x, result.point.y),
    };
  }

  function afterRender() {
    renders++;
    renderInfo = { ...instance.renderer.info.render };
    const { easting, northing } = grid.centre(cell);
    const raw = ground[grid.index(cell)];
    const elevation = mode === 'plan' ? 0 : (map.getElevationFast(easting, northing)?.elevation ?? raw ?? 0);
    const position = project(easting, northing, elevation);
    marker.style.transform = `translate(${position.x}px, ${position.y}px) translate(-50%, -50%)`;
    marker.hidden = position.z < -1 || position.z > 1 || !added;
    const north = project(easting, northing + 100, elevation);
    const angle = Math.atan2(north.x - position.x, position.y - north.y);
    compass.style.transform = `rotate(${angle}rad)`;
    if (mode === 'plan') {
      const worldWidth = (camera.right - camera.left) / camera.zoom;
      const pixelsPerMetre = editor.clientWidth / worldWidth;
      const length = [10, 25, 50, 100, 200, 500, 1000].find(metres => metres * pixelsPerMetre >= 65);
      if (length !== undefined) {
        scale.style.width = `${length * pixelsPerMetre}px`;
        scale.textContent = `${length} m`;
      }
    }
    if (added && !instance.loading && map.getElevationFast(easting, northing)) resolveFirst();
  }

  const render = () => instance.notifyChange(camera);
  function select(nextCell: Cell) {
    cell = nextCell;
    render();
  }
  function setTime(nextTime: number) {
    if (nextTime === time) return;
    const depths = frames.get(nextTime);
    if (!depths) return;
    time = nextTime;
    depthSource.replace(depthTexture(grid, depths));
    render();
  }
  function setMode(nextMode: Mode) {
    mode = nextMode;
    map.terrain = { ...terrain, enabled: mode === 'relief' };
    nav.fit(mode);
    instance.notifyChange(map);
  }

  interface Gesture { id: number; x: number; y: number; dragged: boolean }
  let gesture: Gesture | null = null;
  const listen = { signal: listeners.signal };
  editor.addEventListener('pointerdown', event => {
    if (event.button !== 0 || !event.isPrimary) return;
    gesture = { id: event.pointerId, x: event.clientX, y: event.clientY, dragged: false };
    if (mode === 'plan') editor.setPointerCapture(event.pointerId);
  }, listen);
  editor.addEventListener('pointermove', event => {
    if (gesture?.id !== event.pointerId) return;
    const dx = event.clientX - gesture.x;
    const dy = event.clientY - gesture.y;
    if (!gesture.dragged && Math.hypot(dx, dy) <= 4) return;
    gesture.dragged = true;
    nav.pan(dx, dy);
    gesture.x = event.clientX;
    gesture.y = event.clientY;
  }, listen);
  editor.addEventListener('pointercancel', () => { gesture = null; }, listen);
  editor.addEventListener('pointerup', event => {
    if (gesture?.id !== event.pointerId) return;
    const { dragged } = gesture;
    gesture = null;
    if (!added || dragged) return;
    const bounds = editor.getBoundingClientRect();
    const hit = pick(event.clientX - bounds.left, event.clientY - bounds.top);
    if (hit?.cell) onPick(hit.cell);
  }, listen);
  editor.addEventListener('wheel', event => {
    if (mode !== 'plan') return;
    event.preventDefault();
    nav.zoom(event.deltaY);
  }, { ...listen, passive: false });
  editor.addEventListener('keydown', event => {
    if (mode !== 'plan') return;
    const direction: Record<string, [number, number]> = {
      ArrowLeft: [40, 0], ArrowRight: [-40, 0], ArrowUp: [0, 40], ArrowDown: [0, -40],
    };
    const pan = direction[event.key];
    if (pan) nav.pan(...pan);
    else if (event.key === '+' || event.key === '=') nav.zoom(-120);
    else if (event.key === '-') nav.zoom(120);
    else return;
    event.preventDefault();
  }, listen);

  instance.addEventListener('after-render', afterRender);
  setMode(mode);
  const layers = [heightLayer, landLayer, depthLayer];
  const attached = new Set<typeof layers[number]>();
  const registration = (async () => {
    await instance.add(map);
    if (disposed) return;
    for (const layer of layers) {
      attached.add(layer);
      await map.addLayer(layer);
      if (disposed) return;
    }
    added = true;
    render();
  })();
  let timeout: ReturnType<typeof setTimeout>;
  const deadline = new Promise<never>((_, reject) => {
    timeout = setTimeout(() => reject(new Error('Giro3D did not finish loading the local terrain.')), 20000);
  });
  const ready = Promise.race([registration.then(() => firstRender), deadline])
    .finally(() => clearTimeout(timeout));

  return {
    ready, select, setTime, setMode,
    reset() { nav.fit(); },
    inspect() {
      return { mode, time, cell, renders, loading: instance.loading, bounds: grid.bounds,
        crs: instance.coordinateSystem.srid?.toString(), terrainEnabled: map.terrain.enabled,
        camera: { projection: 'orthographic', direction: camera.getWorldDirection(new Vector3()).toArray() },
        renderer: renderInfo,
      };
    },
    pick, project,
    gpuPick(x: number, y: number) { return pick(x, y, true); },
    terrainAt(easting: number, northing: number) {
      return map.getElevationFast(easting, northing)?.elevation;
    },
    overlayAt(easting: number, northing: number) {
      const color = depthLayer.getPixel({ coordinates: new Coordinates(crs, easting, northing) })?.[0];
      return color ? `#${color.getHexString()}` : null;
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      resolveFirst();
      listeners.abort();
      instance.removeEventListener('after-render', afterRender);
      nav.dispose();
      // Layer initialization may still be using the renderer when React unmounts.
      const release = () => {
        instance.dispose();
        for (const layer of layers) if (!attached.has(layer)) layer.dispose();
      };
      if (added) release();
      else void registration.then(release, release);
    },
  };
}

export type Scene = ReturnType<typeof createScene>;
