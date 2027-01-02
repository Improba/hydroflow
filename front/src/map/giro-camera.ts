import type Instance from '@giro3d/giro3d/core/Instance.js'
import type { OrthographicCamera } from 'three'
import { Vector3 } from 'three'
import { MapControls } from 'three/examples/jsm/controls/MapControls.js'
import { maxZoom } from './grid.ts'
import type { MapMode } from './grid.ts'

export function navigation(instance: Instance, host: HTMLElement, width: number, height: number, reliefHeight: number) {
  const camera = instance.view.camera as OrthographicCamera
  camera.up.set(0, 0, 1)
  const orbit = new MapControls(camera, instance.domElement)
  orbit.enableDamping = false
  orbit.maxPolarAngle = Math.PI * 0.46
  orbit.minPolarAngle = 0.05
  orbit.minZoom = 0.65
  orbit.maxZoom = maxZoom
  const span = Math.max(width, height, reliefHeight)
  let mode: MapMode = 'plan'
  let visibleWidth = width
  let visibleHeight = height
  const refresh = () => instance.notifyChange(camera)

  function resize() {
    const aspect = host.clientWidth / Math.max(1, host.clientHeight)
    if (!aspect) return
    const viewWidth = Math.max(visibleWidth, visibleHeight * aspect) / 0.88
    camera.left = -viewWidth / 2
    camera.right = viewWidth / 2
    camera.top = viewWidth / aspect / 2
    camera.bottom = -camera.top
    camera.updateProjectionMatrix()
    refresh()
  }

  const observer = new ResizeObserver(resize)
  observer.observe(host)

  function fit(next: MapMode = mode) {
    mode = next
    instance.view.setControls(null)
    orbit.enabled = mode === 'relief'
    const centre = new Vector3(width / 2, height / 2, mode === 'relief' ? reliefHeight / 2 : 0)
    camera.position.copy(centre)
    camera.zoom = 1
    if (mode === 'relief') {
      camera.position.add(new Vector3(span * 0.81, -span, span * 0.88))
      camera.up.set(0, 0, 1)
      orbit.target.copy(centre)
    } else {
      camera.position.z = span * 2
      camera.up.set(0, 1, 0)
    }
    camera.lookAt(centre)
    camera.updateMatrixWorld(true)
    visibleWidth = width
    visibleHeight = height
    if (mode === 'relief') {
      visibleWidth = 0
      visibleHeight = 0
      for (const x of [0, width]) {
        for (const y of [0, height]) {
          for (const z of [0, reliefHeight]) {
            const local = new Vector3(x, y, z).applyMatrix4(camera.matrixWorldInverse)
            visibleWidth = Math.max(visibleWidth, 2 * Math.abs(local.x))
            visibleHeight = Math.max(visibleHeight, 2 * Math.abs(local.y))
          }
        }
      }
      instance.view.setControls(orbit)
    }
    resize()
  }

  /** Pixels of the screen across and along the map. A tilted square keeps a pixel when its thinnest side has √2. */
  function pixels(zoom = camera.zoom) {
    const tilt = mode === 'plan' ? 1 : Math.abs(camera.getWorldDirection(new Vector3()).z) / Math.SQRT2
    const perMetre = tilt * instance.domElement.height * zoom / (camera.top - camera.bottom)
    return [width * perMetre, height * perMetre] as const
  }

  function pan(dx: number, dy: number) {
    if (mode !== 'plan') return
    const metresPerPixel = (camera.top - camera.bottom) / host.clientHeight / camera.zoom
    camera.position.x -= dx * metresPerPixel
    camera.position.y += dy * metresPerPixel
    refresh()
  }

  function zoom(delta: number) {
    if (mode !== 'plan') return
    camera.zoom = Math.max(0.65, Math.min(maxZoom, camera.zoom * Math.exp(-delta * 0.0015)))
    camera.updateProjectionMatrix()
    refresh()
  }

  return {
    fit, pan, zoom, pixels,
    dispose() {
      observer.disconnect()
      instance.view.setControls(null)
      orbit.dispose()
    },
  }
}
