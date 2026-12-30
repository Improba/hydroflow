import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { cellCentre, type MapCell, type MapGrid, type MapMode } from './map/grid.ts'
import { StudioMap } from './map/StudioMap.tsx'

interface Probe { name: string; row: number; column: number }

async function json<T>(path: string): Promise<T> {
  const response = await fetch(path)
  if (!response.ok) throw new Error(`Could not load ${path}`)
  return response.json() as Promise<T>
}

async function raster(path: string) {
  const response = await fetch(path)
  if (!response.ok) throw new Error(`Could not load ${path}`)
  const bytes = new DataView(await response.arrayBuffer())
  return Float64Array.from({ length: bytes.byteLength / 4 }, (_, index) => bytes.getFloat32(index * 4, true))
}

const [{ grid, probes }, terrain, firstDepth, nextDepth] = await Promise.all([
  json<{ grid: MapGrid; probes: Probe[] }>('/registration.json'),
  raster('/terrain.f32'),
  raster('/depth.f32'),
  raster('/next-depth.f32'),
])

function Witness() {
  const [mode, setMode] = useState<MapMode>('plan')
  const [time, setTime] = useState<150 | 420>(150)
  const depth = time === 150 ? firstDepth : nextDepth
  const [cell, select] = useState<MapCell | null>(null)
  return <main style={{ width: 1100, margin: '16px auto', fontFamily: 'system-ui' }}>
    <h1 style={{ fontSize: 20 }}>Archived Reyran extract · Water depth at {time} s</h1>
    <div style={{ display: 'flex', alignItems: 'center', gap: 8, height: 28, marginBottom: 8 }}>
      <button onClick={() => setMode('plan')}>Plan</button>
      <button onClick={() => setMode('relief')}>Relief</button>
      <button onClick={() => setTime(420)}>420 s</button>
      {probes.map(probe => <button key={probe.name} onClick={() => select(cellCentre(grid, probe.row, probe.column))}>{probe.name}</button>)}
      <button onClick={() => select(null)}>Clear probe</button>
      <output>{cell && `${cell.row}/${cell.column} ${depth[cell.index]}`}</output>
    </div>
    <div style={{ height: 1000 }}>
      <StudioMap grid={grid} terrain={terrain} field={depth} mode={mode} selectedCell={cell} onSelectCell={select} />
    </div>
  </main>
}

const root = document.querySelector('#root')
if (!root) throw new Error('Missing witness root')
createRoot(root).render(<Witness />)
