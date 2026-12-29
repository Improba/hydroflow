import { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { initialTime, loadArchive, sampleState } from './archive';
import type { Archive, Cell } from './archive';
import type { Mode } from './camera';
import { createScene } from './scene';
import type { Scene } from './scene';
import './style.css';

declare global {
  interface Window { giroTrial?: Scene; unmountGiroTrial?: () => void }
}

const sameCell = (left: Cell, right: Cell) => left.row === right.row && left.column === right.column;
const metres = new Intl.NumberFormat('en-GB', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

function Workspace({ archive }: { archive: Archive }) {
  const initialCell = archive.probes[0]!.cell;
  const [mode, setMode] = useState<Mode>('plan');
  const [time, setTime] = useState(initialTime);
  const [cell, setCell] = useState<Cell>(initialCell);
  const [status, setStatus] = useState('Loading Giro3D terrain…');
  const mapHost = useRef<HTMLDivElement>(null);
  const marker = useRef<HTMLDivElement>(null);
  const compass = useRef<HTMLElement>(null);
  const scale = useRef<HTMLDivElement>(null);
  const scene = useRef<Scene>(null);
  const probeIndex = archive.probes.findIndex(probe => sameCell(probe.cell, cell));
  const { easting, northing } = archive.grid.centre(cell);
  const index = archive.grid.index(cell);
  const elevation = archive.ground[index];
  const depth = archive.frames.get(time)?.[index];
  const state = sampleState(depth);
  const depthLabel = state === 'missing' ? 'Missing' : metres.format(depth!);
  const depthText = state === 'wet' && depth! < 0.005 ? '<0.01' : depthLabel;
  const ready = status === '';

  useEffect(() => {
    let controller: Scene;
    try {
      controller = createScene(mapHost.current!, marker.current!, compass.current!, scale.current!, archive,
        { cell: initialCell, time: initialTime, mode: 'plan' }, setCell);
    } catch (error) {
      setStatus(`Map unavailable. ${String(error)}`);
      return;
    }
    scene.current = controller;
    window.giroTrial = controller;
    let active = true;
    controller.ready.then(() => {
      if (active) setStatus('');
    }).catch(error => {
      if (active) setStatus(`Map unavailable. ${String(error)}`);
    });
    return () => {
      active = false;
      scene.current = null;
      delete window.giroTrial;
      controller.dispose();
    };
  }, [archive, initialCell]);

  useEffect(() => { scene.current?.select(cell); }, [cell]);
  useEffect(() => { scene.current?.setTime(time); }, [time]);
  useEffect(() => { scene.current?.setMode(mode); }, [mode]);

  return <main className="workspace">
    <header className="study-heading">
      <div>
        <p className="identity"><span className="brand-mark" aria-hidden="true">≈</span> HydroFlow</p>
        <h1>Reyran valley</h1>
        <p className="subtitle">Archived 2D water depth on IGN LiDAR HD terrain</p>
      </div>
      <p className="qualification"><span aria-hidden="true" /> Unvalidated exercise</p>
    </header>
    <div className="workspace-grid">
      <section className="map-card" aria-label="Map and archive controls">
        <div className="map-toolbar">
          <div className="segmented" role="group" aria-label="Map view">
            {(['plan', 'relief'] as const).map(item => <button key={item} type="button"
              aria-pressed={mode === item} disabled={!ready} onClick={() => setMode(item)}>
              {item === 'plan' ? 'Plan' : 'Relief'}
            </button>)}
          </div>
          <button type="button" className="reset" onClick={() => scene.current?.reset()} disabled={!ready}>
            Reset view
          </button>
        </div>
        <div className="map" data-testid="map" data-ready={String(ready)} data-mode={mode} data-time={time}>
          <div ref={mapHost} className="map-host" />
          <div ref={marker} className="map-pin" aria-hidden="true" hidden />
          <div className="north" aria-label="Grid north">
            <span ref={compass} aria-hidden="true">N<span /></span>
          </div>
          <p className="map-caption">
            {mode === 'plan' ? 'Lambert-93 · 5 m grid' : '2D depth draped on terrain · 1× elevation'}
          </p>
          <div className="map-scale" ref={scale} hidden={!ready || mode !== 'plan'} />
          {status && <p role="status" className="status">{status}</p>}
        </div>
        <div className="timeline">
          <div className="timeline-title">
            <h2>Archive time</h2>
            <p>{mode === 'plan' ? 'Drag to pan · Scroll to zoom' :
              'Drag to pan · Right-drag to rotate · Scroll to zoom'}</p>
          </div>
          <div className="frames" role="group" aria-label="Archive time">
            {archive.times.map(value => <button key={value} type="button" aria-pressed={value === time}
              onClick={() => setTime(value)}>{value} s</button>)}
          </div>
        </div>
      </section>
      <aside className="details" aria-label="Archive details">
        <section className="detail-card" data-testid="sample" data-row={cell.row} data-column={cell.column}
          data-state={state} data-depth={state === 'missing' ? '' : depth}>
          <h2>Selected cell</h2>
          <label htmlFor="probe">Archive probe</label>
          <select id="probe" value={probeIndex} onChange={event => {
            const probe = archive.probes[Number(event.target.value)];
            if (probe) setCell(probe.cell);
          }}>
            <option value={-1} disabled>Map selection</option>
            {archive.probes.map((probe, index) =>
              <option key={probe.label} value={index}>{probe.label}</option>)}
          </select>
          <div className="depth-reading" aria-live="polite">
            <div className="metric-label">Water depth</div>
            <strong>
              {depthText}
              {state !== 'missing' && <small> m</small>}
            </strong>
            <span>{state === 'dry' ? 'Dry at this instant' : <>{time} s · Archived grid value</>}</span>
          </div>
          <dl className="sample-meta">
            <div><dt>Terrain altitude</dt>
              <dd>{Number.isFinite(elevation) ? `${metres.format(elevation!)} m` : 'Missing'}</dd></div>
            <div><dt>Easting</dt><dd>{metres.format(easting)} m</dd></div>
            <div><dt>Northing</dt><dd>{metres.format(northing)} m</dd></div>
            <div><dt>Source row, column</dt><dd>{cell.row}, {cell.column}</dd></div>
          </dl>
        </section>
        <section className="detail-card legend">
          <h2>Water depth <span>(m)</span></h2>
          <div className="ramp" aria-label="Depth in metres, from light green to deep blue">
            <span>&lt;1</span><span>1–&lt;5</span><span>5–&lt;15</span><span>15+</span>
          </div>
          <div className="legend-states"><span><i className="dry" /> Dry (0 m)</span>
            <span><i className="missing" /> Missing depth</span></div>
        </section>
        <section className="provenance">
          <h2>Source and limits</h2>
          <p>IGN LiDAR HD · June 2022<br />Licence Ouverte 2.0 · NGF-IGN69</p>
          <p>Fictional breach exercise. The archive has no hydraulic exclusion mask.</p>
        </section>
      </aside>
    </div>
  </main>;
}

function App() {
  const [archive, setArchive] = useState<Archive>();
  const [error, setError] = useState('');
  useEffect(() => {
    const request = new AbortController();
    loadArchive(request.signal).then(setArchive).catch(error => {
      if (!request.signal.aborted) setError(`Archive unavailable. ${String(error)}`);
    });
    return () => request.abort();
  }, []);
  if (archive) return <Workspace archive={archive} />;
  return <p className="startup" role="status">{error || 'Loading the Reyran archive…'}</p>;
}

const root = createRoot(document.getElementById('root')!);
window.unmountGiroTrial = () => { root.unmount(); delete window.unmountGiroTrial; };
root.render(<App />);
