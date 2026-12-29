import uPlot from 'uplot';
import { planView, reliefView } from './renderers.mjs';

const element = id => document.getElementById(id);
const clock = element('clock');
const selector = element('probe');
const labels = ['Gorge', 'Confluence', 'Downstream'];
const gold = '#edc17a';
const line = '#7df1dc';
const status = element('status');

async function get(name, read) {
  const response = await fetch(name);
  if (!response.ok) throw new Error('Cannot read ' + name);
  return response[read]();
}

function paint(grid, ground, field, probe, relief) {
  const { nx, ny, row, column } = grid;
  const canvas = document.createElement('canvas');
  canvas.width = nx;
  canvas.height = ny;
  const context = canvas.getContext('2d');
  const image = context.createImageData(nx, ny);
  for (let y = 0; y < ny; y++) {
    for (let x = 0; x < nx; x++) {
      const i = y * nx + x;
      const pixel = ((ny - 1 - y) * nx + x) * 4;
      const z = ground[i];
      const hills = relief && x && y < ny - 1 ? 2 * (z - ground[i - 1] + ground[i + nx] - z) : 0;
      const shade = Number.isFinite(z) ? 42 + z * .16 + (Number.isFinite(hills) ? Math.min(20, Math.max(-18, hills)) : 0) : 16;
      const water = Math.min(1, Math.sqrt(field[i] / 20));
      image.data.set(field[i] >= .01 ?
        [172 - 133 * water, 228 - 121 * water, 232 - 46 * water, 255] :
        [shade, shade + 9, shade + 7, 255], pixel);
    }
  }
  context.putImageData(image, 0, 0);
  context.beginPath();
  context.arc(probe.colonne - column + .5, ny - (probe.ligne - row) - .5, 3.5, 0, 2 * Math.PI);
  context.fillStyle = gold;
  context.fill();
  context.strokeStyle = '#0e1719';
  context.stroke();
  return canvas;
}


function chart(host, times, limit, values, showTime) {
  const graph = new uPlot({
    width: host.clientWidth, height: host.clientHeight,
    padding: [8, 28, 0, 0],
    legend: { show: false }, cursor: { show: false },
    scales: { x: { time: false, range: [0, times.at(-1)] }, y: { range: [0, limit] } },
    axes: [
      { size: 25, stroke: '#abc2c4', grid: { stroke: '#35474c' }, splits: () => [0, 450, 900, 1350, 1800] },
      { size: 44, stroke: '#abc2c4', grid: { stroke: '#35474c' } }
    ],
    series: [{}, { stroke: line, width: 1.7, points: { show: false } }],
    hooks: { draw: [plot => {
      for (const [time, color] of [[showTime.selected, '#f4f8f8'], [showTime.hover, gold]]) {
        if (time === null) continue;
        const x = plot.valToPos(time, 'x', true);
        plot.ctx.beginPath();
        plot.ctx.moveTo(x, plot.bbox.top);
        plot.ctx.lineTo(x, plot.bbox.top + plot.bbox.height);
        plot.ctx.lineWidth = devicePixelRatio;
        plot.ctx.strokeStyle = color;
        plot.ctx.stroke();
      }
    }] }
  }, [times, values], host);
  const position = event => {
    const left = graph.over.getBoundingClientRect().left;
    return times[Math.min(times.length - 1, Math.max(0, Math.round(graph.posToVal(event.clientX - left, 'x') / 5)))];
  };
  graph.over.onpointermove = event => showTime.preview(position(event));
  graph.over.onpointerleave = () => showTime.preview(null);
  graph.over.onclick = event => showTime.commit(position(event));
  new ResizeObserver(() => graph.setSize({ width: host.clientWidth, height: host.clientHeight })).observe(host);
  return graph;
}

async function start() {
  const { grid, probes, frames } = await get('extract.json', 'json');
  const fields = await Promise.all(['terrain', ...frames].map(async name => new Float32Array(await get(name + '.f32', 'arrayBuffer'))));
  const [ground, ...water] = fields;
  const { t_s: times, sondes: sensors } = probes;
  for (const [i, label] of labels.entries()) selector.add(new Option(label, i));
  element('workspace').hidden = false;
  let mode = 'plan';
  let activeProbe = 0;
  let frameIndex = -1;
  let render;
  const showTime = {
    selected: 0, hover: null,
    commit(time) {
      this.selected = time;
      this.hover = null;
      const next = frames.findLastIndex(saved => saved <= time);
      if (next !== frameIndex) {
        frameIndex = next;
        render();
      }
      clock.value = time;
      element('selected').textContent = time + ' s';
      update();
    },
    preview(time) {
      this.hover = time;
      update();
    }
  };
  const max = key => Math.ceil(Math.max(...sensors.flatMap(sensor => sensor[key])) / 5) * 5;
  const depth = chart(element('depth'), times, max('h_m'), sensors[0].h_m, showTime);
  const speed = chart(element('speed'), times, max('vitesse_m_s'), sensors[0].vitesse_m_s, showTime);
  const flat = await planView(element('flat'), grid);
  let raised;

  function read(prefix, time) {
    const sensor = sensors[activeProbe];
    const index = time === null ? -1 : times.indexOf(time);
    element(prefix + '-time').textContent = time ?? '—';
    element(prefix + '-depth').textContent = index < 0 ? '—' : sensor.h_m[index] ?? 'Unavailable';
    element(prefix + '-speed').textContent = index < 0 ? '—' : sensor.vitesse_m_s[index] ?? 'Unavailable';
  }
  function update() {
    depth.redraw(false, false);
    speed.redraw(false, false);
    read('reading', showTime.selected);
    read('hover', showTime.hover);
  }
  render = () => {
    const renderer = mode === 'plan' ? flat : (raised ??= reliefView(element('raised'), grid, ground));
    const sensor = sensors[activeProbe];
    const image = paint(grid, ground, water[frameIndex], sensor, mode === 'relief');
    renderer.render(image);
    const cell = (sensor.ligne - grid.row) * grid.nx + sensor.colonne - grid.column;
    const value = water[frameIndex][cell];
    const time = frames[frameIndex];
    element('frame').textContent = 'Map frame ' + time + ' s · Included frames: ' + frames.join(', ') + ' s';
    element('cell-time').textContent = time;
    element('cell-depth').textContent = Number.isFinite(value) ? String(value) : 'Missing';
    element('coordinates').textContent = 'Probe in Lambert-93: E ' + sensor.x_m + ' m, N ' + sensor.y_m + ' m';
    element('map').dataset.frame = time;
    element('map').dataset.renderer = renderer.renderer();
  };
  function choose(view) {
    mode = view;
    element('projection').textContent = view === 'plan' ? 'Plan · Georeferenced 2D field' : 'Relief · 2D water depth draped over terrain';
    element('flat').hidden = view !== 'plan';
    element('raised').hidden = view !== 'relief';
    for (const id of ['plan', 'relief']) element(id).ariaPressed = String(view === id);
    render();
  }
  clock.oninput = () => showTime.commit(Number(clock.value));
  selector.onchange = () => {
    activeProbe = Number(selector.value);
    depth.setData([times, sensors[activeProbe].h_m]);
    speed.setData([times, sensors[activeProbe].vitesse_m_s]);
    render();
    update();
  };
  for (const id of ['plan', 'relief']) element(id).onclick = () => {
    try {
      choose(id);
      status.hidden = true;
    } catch (error) {
      choose('plan');
      status.textContent = 'Relief view unavailable: ' + error.message;
      status.hidden = false;
    }
  };
  showTime.commit(0);
  choose('plan');
  new ResizeObserver(render).observe(element('map'));
  status.hidden = true;
}
start().catch(error => {
  element('workspace').hidden = true;
  status.textContent = 'Could not open the local extract: ' + error.message;
});
