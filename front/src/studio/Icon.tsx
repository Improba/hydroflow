import type { SVGProps } from 'react'

const paths = {
  arrow: 'M4 12h15m-6-6 6 6-6 6',
  back: 'M20 12H5m6 6-6-6 6-6',
  archive: 'M4 8h16v12H4zM3 4h18v4H3zm6 8h6',
  bolt: 'm13 2-9 12h7l-1 8 10-12h-7z',
  check: 'm5 12 4 4L19 6',
  chevron: 'm9 6 6 6-6 6',
  clock: 'M12 7v5l3 2m6-2a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z',
  close: 'm6 6 12 12M18 6 6 18',
  data: 'M4 6c0-2 16-2 16 0s-16 2-16 0Zm0 0v12c0 2 16 2 16 0V6M4 12c0 2 16 2 16 0',
  droplet: 'M12 3C10 6 5 11 5 15a7 7 0 0 0 14 0c0-4-5-9-7-12Z',
  file: 'M6 3h7l5 5v13H6zM13 3v6h5M9 13h6m-6 4h6',
  folder: 'M3 7V5h7l2 2h9v13H3z',
  grid: 'M3 3h18v18H3zM9 3v18m6-18v18M3 9h18M3 15h18',
  layers: 'm12 3 9 5-9 5-9-5zm-9 9 9 5 9-5m-18 4 9 5 9-5',
  limits: 'M12 3 2 20h20zM12 9v5m0 3h.01',
  lock: 'M6 10h12v10H6zm2 0V7a4 4 0 0 1 8 0v3m-4 4v2',
  map: 'm3 6 6-3 6 3 6-3v15l-6 3-6-3-6 3zm6-3v15m6-12v15',
  pause: 'M8 5h2v14H8zm6 0h2v14h-2z',
  pin: 'M19 10c0 5-7 11-7 11S5 15 5 10a7 7 0 0 1 14 0Zm-5 0a2 2 0 1 1-4 0 2 2 0 0 1 4 0Z',
  play: 'm8 5 12 7-12 7z',
  plus: 'M12 5v14M5 12h14',
  refresh: 'M20 10a8 8 0 0 0-14-4L3 9m0-5v5h5m-4 5a8 8 0 0 0 14 4l3-3m0 5v-5h-5',
  relief: 'm2 19 7-12 4 6 3-4 6 10zM7 10l2 1 2-1',
  signal: 'M3 12h4l3-7 4 14 3-7h4',
  sliders: 'M4 6h16M4 12h16M4 18h16M8 4v4m8 2v4m-6 2v4',
  step: 'm6 5 10 7-10 7zm12 0v14',
  upload: 'M4 15v5h16v-5m-8 1V4m-5 5 5-5 5 5',
  wave: 'M3 8c3-4 6 4 9 0s6-4 9 0M3 13c3-4 6 4 9 0s6-4 9 0M3 18c3-4 6 4 9 0s6-4 9 0',
} as const

export type IconName = keyof typeof paths

export function Icon({ name, ...props }: SVGProps<SVGSVGElement> & { name: IconName }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18" fill="none"
      stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" {...props}>
      <path d={paths[name]} />
    </svg>
  )
}
