import { Map as PlanMap, setWorkerUrl } from 'maplibre-gl';
import { Deck } from '@deck.gl/core';
import { BitmapLayer } from '@deck.gl/layers';
import * as T from 'three';

const background = '#0e1719';

// E1 local geographic approximation around the centre of the original 5 m grid.
function geographic(grid, x, y) {
  const latitude = 43.504449949;
  const longitude = 6.758974197;
  const cosLat = Math.cos(latitude * Math.PI / 180);
  return [
    longitude + (grid.column + x - 200) * grid.dx / (111319.49 * cosLat),
    latitude + (grid.row + y - 300) * grid.dx / 111319.49
  ];
}

export async function planView(target, grid) {
  setWorkerUrl(new URL('maplibre-gl-worker.mjs', document.baseURI).href);
  const southwest = geographic(grid, 0, 0);
  const northeast = geographic(grid, grid.nx, grid.ny);
  const map = new PlanMap({
    container: target, style: { version: 8, sources: {}, layers: [
      { id: 'background', type: 'background', paint: { 'background-color': background } }
    ] }, center: geographic(grid, grid.nx / 2, grid.ny / 2),
    attributionControl: false, interactive: false
  });
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:absolute;inset:0;pointer-events:none';
  target.append(canvas);
  const deck = new Deck({ canvas, useDevicePixels: false });
  await new Promise((resolve, reject) => {
    map.once('load', resolve);
    map.once('error', event => reject(event.error));
  });
  return {
    render(image) {
      map.resize();
      map.fitBounds([southwest, northeast], { padding: 12, duration: 0 });
      const { lng, lat } = map.getCenter();
      deck.setProps({
        width: target.clientWidth, height: target.clientHeight,
        viewState: { longitude: lng, latitude: lat, zoom: map.getZoom(), pitch: 0, bearing: 0 },
        layers: [new BitmapLayer({
          id: 'archived-depth', image, bounds: [...southwest, ...northeast],
          textureParameters: { magFilter: 'nearest', minFilter: 'nearest' }
        })]
      });
      deck.redraw('HydroFlow archived frame');
    },
    renderer: () => describe(canvas.getContext('webgl2'))
  };
}

export function reliefView(target, grid, terrain) {
  const renderer = new T.WebGLRenderer({ antialias: true });
  const scene = new T.Scene();
  scene.background = new T.Color(background);
  target.append(renderer.domElement);
  const { nx, ny, dx } = grid;
  const geometry = new T.PlaneGeometry(nx * dx, ny * dx, nx - 1, ny - 1);
  const coordinates = geometry.getAttribute('position');
  for (let vertex = 0; vertex < coordinates.count; vertex++) {
    const row = ny - 1 - Math.floor(vertex / nx);
    const value = terrain[row * nx + vertex % nx];
    coordinates.setZ(vertex, Number.isFinite(value) ? value : 0);
  }
  const texture = new T.CanvasTexture();
  texture.colorSpace = T.SRGBColorSpace;
  texture.magFilter = T.NearestFilter;
  texture.minFilter = T.NearestFilter;
  const material = new T.MeshBasicMaterial({ map: texture });
  scene.add(new T.Mesh(geometry, material));
  const camera = new T.OrthographicCamera(-1, 1, 1, -1, 1, 12000);
  camera.up.set(0, 0, 1);
  camera.position.set(550, -2200, 2850);
  camera.lookAt(0, 0, 55);
  return {
    render(image) {
      const width = target.clientWidth;
      const height = target.clientHeight;
      const aspect = width / height;
      const halfHeight = Math.max(ny * dx / 2, nx * dx / aspect * .7);
      renderer.setSize(width, height);
      Object.assign(camera, { left: -halfHeight * aspect, right: halfHeight * aspect, top: halfHeight, bottom: -halfHeight });
      camera.updateProjectionMatrix();
      texture.image = image;
      texture.needsUpdate = true;
      renderer.render(scene, camera);
    },
    renderer: () => describe(renderer.getContext())
  };
}

function describe(gl) {
  const extension = gl.getExtension('WEBGL_debug_renderer_info');
  return gl.getParameter(extension ? extension.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
}
