export const map = {
  label: 'Study map', legend: 'Map legend', north: 'North is up', planCanvas: 'Plan map, local canvas', plan: 'Plan map, Giro3D', relief: 'Relief map, Giro3D',
  rendering: 'Rendering map…', noTerrain: 'Relief unavailable. This archive has no terrain elevations. Showing Plan.',
  noRelief: 'Relief unavailable. This device could not render the terrain. Showing Plan.', reliefView: 'Relief · Terrain view · Vertical scale 1×', local: 'Plan · Local rendering',
  titles: { depth: 'Water depth', velocity: 'Velocity', scalar: 'Signal', speed: 'Speed', extent: 'Inundation extent' },
  bands: {
    depth: ['<0.25', '0.25–1', '1–3', '≥3'],
    velocity: ['<−3', '−3 to −1.5', '−1.5 to −0.5', '−0.5 to 0.5', '0.5 to 1.5', '1.5 to 3', '≥3'],
    scalar: ['Negative', 'Zero', 'Positive'], speed: ['<0.5', '0.5–1.5', '1.5–3', '≥3'], extent: ['Inundated'],
  },
  reduced: (cells: number, finest: number) => `Reduced map: a dot is ${cells} × ${cells} cells (strongest water value, mean ground). ${finest === 1 ? 'Zoom in for detail' : finest < cells ? `Zooming in goes down to ${finest} × ${finest}` : 'Zooming in shows no more'}`,
  dry: 'Dry', missing: 'Missing', unknown: 'Unknown', contours: (interval: string) => `Terrain contours every ${interval} m`,
  unverified: (why: string) => `Applicability unverified · ${why}`, exclusion: 'Registered exclusion', noExclusion: 'Registered mask has no excluded cells',
  basemap: {
    off: 'Basemap off', notice: 'Enabling Plan IGN sends the study extent in Lambert-93 to IGN Géoplateforme.', extent: (bounds: string) => `${bounds} m (west, south, east, north)`,
    enable: 'Enable Plan IGN', disable: 'Disable basemap', loading: 'Loading Plan IGN', unavailable: 'Plan IGN unavailable. Local map is available.', credit: 'Plan IGN © IGN · Open Licence 2.0',
  },
}
