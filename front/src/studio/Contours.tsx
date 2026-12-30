const levels = Array.from({ length: 22 }, (_, index) => index)

function contour(level: number, mirror: boolean) {
  return Array.from({ length: 67 }, (_, index) => {
    const x = index * 10 - 25
    const cross = (mirror ? -x : x) / 138
    const slope = level * 17 - 50
    const y = slope + Math.sin(cross + slope / 96) * 51
      + Math.cos(cross * 1.65 + slope / 76) * 22
      + Math.sin(cross * 0.62) * 42
    return `${index === 0 ? 'M' : 'L'}${x} ${y.toFixed(1)}`
  }).join('')
}

export function Contours({ variant = 'valley' }: { variant?: 'valley' | 'channel' }) {
  const mirrored = variant === 'channel'
  return (
    <svg viewBox="0 0 620 280" preserveAspectRatio="xMidYMid slice" aria-hidden="true"
      className={`contour-design contour-${variant}`}>
      <path className="contour-cross" d="M0 56h620M0 112h620M0 168h620M0 224h620M62 0v280m62-280v280m62-280v280m62-280v280m62-280v280m62-280v280m62-280v280m62-280v280m62-280v280" />
      {levels.map(level => <path key={level} data-major={level % 4 === 0} d={contour(level, mirrored)} />)}
      <path className="contour-water" fill="none" d={contour(12, mirrored)} />
      <path className="contour-waterline" fill="none" d={contour(12, mirrored)} />
    </svg>
  )
}
