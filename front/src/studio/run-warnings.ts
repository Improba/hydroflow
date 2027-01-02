const outletWarning = /^Free outflow (admitted backflow|used approximate critical or subcritical extrapolation) from t=([0-9.e+-]+) s\./
const seconds = new Intl.NumberFormat('en-GB', { maximumFractionDigits: 2 })

export function describeOutletWarning(message: string) {
  const match = outletWarning.exec(message)
  if (!match) return null
  const elapsed = Number(match[2])
  if (!Number.isFinite(elapsed) || elapsed < 0) return null
  const label = match[1] === 'admitted backflow' ? 'Water entered through a free outlet'
    : 'Free outflow used an approximate boundary condition, so the result may depend on the initial water'
  const time = elapsed > 0 && elapsed < 0.01 ? 'before 0.01 s' : `at ${seconds.format(elapsed)} s`
  return `${label}. First recorded ${time} of simulated time.`
}
