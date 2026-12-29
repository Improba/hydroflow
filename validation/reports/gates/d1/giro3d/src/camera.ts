import type Instance from '@giro3d/giro3d/core/Instance.js';
import { OrthographicCamera, Vector3 } from 'three';
import { MapControls } from 'three/examples/jsm/controls/MapControls.js';
import type { Grid } from './archive';

export type Mode = 'plan' | 'relief';

export function navigation(instance: Instance, host: HTMLElement, grid: Grid, min: number, max: number) {
  const camera = instance.view.camera as OrthographicCamera;
  camera.up.set(0, 0, 1);
  const orbit = new MapControls(camera, instance.domElement);
  orbit.enableDamping = false;
  orbit.maxPolarAngle = Math.PI * 0.44;
  orbit.minPolarAngle = 0.07;
  orbit.minZoom = 0.65;
  orbit.maxZoom = 24;
  const { xmin, xmax, ymin, ymax } = grid.bounds;
  const centre = new Vector3((xmin + xmax) / 2, (ymin + ymax) / 2, (min + max) / 2);
  let mode: Mode = 'plan';
  let visibleWidth = 0;
  let visibleHeight = 0;

  function resize() {
    const aspect = host.clientWidth / Math.max(1, host.clientHeight);
    if (!aspect) return;
    const width = Math.max(visibleWidth, visibleHeight * aspect) * 1.14;
    camera.left = -width / 2;
    camera.right = width / 2;
    camera.top = width / aspect / 2;
    camera.bottom = -camera.top;
    camera.updateProjectionMatrix();
    instance.notifyChange(camera);
  }

  const observer = new ResizeObserver(resize);
  observer.observe(host);

  function fit(next: Mode = mode) {
    mode = next;
    // Deregister before a mode switch so this cannot duplicate control listeners.
    instance.view.setControls(null);
    orbit.enabled = mode === 'relief';
    camera.position.copy(centre);
    if (mode === 'relief') {
      camera.position.add(new Vector3(1850, -1300, 1700));
      orbit.target.copy(centre);
    } else {
      camera.position.z = 3000;
    }
    camera.zoom = 1;
    camera.up.set(0, 1, 0);
    if (mode === 'relief') camera.up.set(0, 0, 1);
    camera.lookAt(centre);
    camera.updateMatrixWorld(true);
    visibleWidth = 0;
    visibleHeight = 0;
    for (const x of [xmin, xmax]) {
      for (const y of [ymin, ymax]) {
        for (const z of mode === 'relief' ? [min, max] : [0]) {
          const local = new Vector3(x, y, z).applyMatrix4(camera.matrixWorldInverse);
          visibleWidth = Math.max(visibleWidth, 2 * Math.abs(local.x));
          visibleHeight = Math.max(visibleHeight, 2 * Math.abs(local.y));
        }
      }
    }
    if (mode === 'relief') instance.view.setControls(orbit);
    resize();
  }

  function pan(dx: number, dy: number) {
    if (mode !== 'plan') return;
    const metresPerPixel = (camera.top - camera.bottom) / host.clientHeight / camera.zoom;
    camera.position.x -= dx * metresPerPixel;
    camera.position.y += dy * metresPerPixel;
    instance.notifyChange(camera);
  }

  function zoom(delta: number) {
    if (mode !== 'plan') return;
    camera.zoom = Math.min(24, Math.max(0.65, camera.zoom * Math.exp(-delta * 0.0015)));
    camera.updateProjectionMatrix();
    instance.notifyChange(camera);
  }

  return {
    fit, pan, zoom,
    dispose() {
      observer.disconnect();
      instance.view.setControls(null);
      orbit.dispose();
    },
  };
}
