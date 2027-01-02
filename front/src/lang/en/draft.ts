/** The New study screen. Numbers arrive already written for the language. */
const edges = { north: 'north', east: 'east', south: 'south', west: 'west' }
const count = (many: number, one: string) => `${many} ${one}${many === 1 ? '' : 's'}`

export const draft = {
  page: {
    title: 'New study', back: 'Studies', name: 'Study name', nameHint: 'For example: North valley, autumn flood',
    saved: 'Saved as you go. You can close this page.', saving: 'Saving…', next: 'Next: ', opening: 'Opening your study…', unreadable: 'Could not open this study',
    changed: (what: string) => `This study was changed somewhere else, for example by your assistant${what && `: ${what}`}. You now see the latest answers.`,
    unsaved: (what: string) => `Not saved: ${what}`,
    understood: 'OK', resume: 'Continue your last study',
  },
  steps: {
    ground: { title: 'Ground', question: 'What ground does the water run over?' },
    water: { title: 'Water', question: 'Where does water come in, and where does it leave?' },
    friction: { title: 'Friction', question: 'How much does the ground slow the water?' }, question: { title: 'Question', question: 'What do you want to know?' },
    run: { title: 'Run', question: 'Ready to run?' },
  },
  answers: {
    name: 'study name', terrain: 'elevation file', bed: 'river bed', river: 'where the river comes in',
    discharge_m3_s: 'discharge', river_slope: 'river slope', outlet: 'where the water leaves', outflow: 'after the edge',
    start: 'water at the start', friction: 'roughness', duration_s: 'how long to simulate', depth_threshold_m: 'depth to watch', places: 'places to follow',
  },
  map: {
    label: 'Map of the ground', empty: 'The map appears here', emptyNote: 'Choose an elevation file to start.', sizeNote: 'Choose the size of the cells first.',
    loading: 'Drawing the ground…', problem: 'The map cannot be shown', move: 'Drag to move the map. Scroll to zoom.',
    first: 'Click one end of the opening, on the edge of the ground.', second: 'Now click the other end.',
    far: 'That is far from the edge. Click close to the edge of the ground.',
    corner: 'Click one corner of the part to keep.', opposite: 'Now click the opposite corner.', cornerHere: 'First corner',
    place: 'Click the place on the map.', cancel: 'Cancel', start: 'First end', river: 'Water comes in', outlet: 'Water leaves', here: 'Here',
  },
  ground: {
    file: 'Elevation file', fileHint: 'A GeoTIFF, or a ZIP that holds one, in French Lambert-93 coordinates. It stays on this computer.',
    source: 'Where does it come from?', licence: 'Licence', date: 'Date of the data', dateHint: 'The year is enough: 2026, 2026-03 or 2026-03-13.', vertical: 'What are heights measured from?',
    verticalNote: 'This file does not say what its heights are measured from. Studio reads NGF-IGN69 only. Say how you know it applies.',
    use: 'Use this ground', reading: 'Reading the file…', replace: 'Choose another file', keep: 'Keep this ground',
    facts: (part: boolean, width: string, height: string, cell: string, low: string, high: string) =>
      `${part ? 'Part kept' : 'Whole ground'}: ${width} × ${height} m, in cells of ${cell} m. Heights from ${low} to ${high} m.`,
    limits: (west: string, east: string, south: string, north: string) => `Easting ${west} to ${east}, northing ${south} to ${north}.`,
    large: 'This ground is large. Choose the size of the cells.', long: 'This ground is too large. Keep only a part of it.',
    effect: 'Each cell keeps one height, the average of the ground it covers. Large cells erase dikes and narrow river beds. Small cells make the calculation longer.',
    size: (metres: string) => `${metres} m`, count: (cells: string) => `${cells} cells`, resize: 'Change the size of the cells', finer: 'This part allows smaller cells',
    part: 'Keep only a part', show: 'Show it on the map', type: 'Or type its limits, in metres:', west: 'West', east: 'East', south: 'South', north: 'North',
    keepPart: 'Keep this part', whole: 'Go back to the whole ground',
    lost: (names: string) => `This choice leaves these answers outside the ground. They will be asked again: ${names}.`, sure: 'Continue', stay: 'Change nothing',
    bed: 'Do these heights include the river bed?', yes: 'Yes', no: 'No',
    bedSource: 'How do you know?', bedAssumption: 'What do they show in the river?', bedAssumptionHint: 'For example: the water surface on the day of the survey.',
  },
  water: {
    river: 'Water comes in', outlet: 'Water leaves', show: 'Show it on the map', again: 'Show it again',
    typed: 'Or type its position', edge: 'Which side?', sides: { north: 'North', east: 'East', south: 'South', west: 'West' }, from: 'From (m)', to: 'To (m)',
    range: (low: string, high: string) => `This side goes from ${low} to ${high} m.`,
    opening: (drawn: string, open: string, cell: string, edge: keyof typeof edges) => drawn === open
      ? `${open} m open on the ${edges[edge]} side.`
      : `${drawn} m drawn, ${open} m open on the ${edges[edge]} side: the calculation uses whole ${cell} m cells.`,
    flood: (curve: string) => `The discharge changes over time: ${curve}. A number below replaces it.`, known: (curve: string) => `The water level is known there: ${curve}. A choice below replaces it.`,
    discharge: 'Discharge (m³/s)', dischargeHint: 'Of the whole river, not per metre of width.',
    slopeBefore: 'River slope before the edge, if you know it', slopeBeforeField: 'Slope (m/m)',
    slopeBeforeHint: 'For example 0.002, which is 2 m down over 1 km. Without it, the level where the river enters may be too low.',
    after: 'What is beyond the edge?', goesOn: 'The river goes on, with a slope', slope: 'Slope after the edge (m/m)',
    slopeHint: 'For example 0.002, which is 2 m down over 1 km.', free: 'Nothing holds the water back',
    start: 'At the start', dry: 'The ground is dry', wet: 'There is already water',
    level: 'Water level (m)', levelHint: 'In the same heights as the ground. Every hollow below this level is filled.',
  },
  curve: {
    range: (low: string, high: string) => `from ${low} to ${high}`, peak: (time: string) => `peak after ${time}`, top: (time: string) => `highest after ${time}`,
    millions: (value: string) => `${value} million m³`,
  },
  friction: {
    title: 'Friction of the ground', roughness: 'The ground slows the water', none: 'No friction', noneNote: 'The water will go too fast and stay too low.',
    n: 'Roughness (Manning n, s/m^1/3)', nHint: 'How much the surface slows the water: from about 0.02 for smooth ground to 0.1 for dense plants. Not sure? Ask someone who knows the river.',
    source: 'Where does this value come from?',
  },
  question: {
    duration: 'How long to simulate', unit: 'Unit', min: 'minutes', h: 'hours', s: 'seconds', threshold: 'Count the time above this depth (m)',
    places: 'Places to follow', placesHint: 'You get the highest depth there.',
    add: 'Add a place', none: 'No place for now', noneSaved: 'No place to follow.', name: 'Name of the place', easting: 'Easting (m)', northing: 'Northing (m)',
    save: 'Save this place', remove: 'Remove', removeOutside: (names: string) => `Remove every place outside the ground: ${names}`, where: 'Click the map, or type the position.',
  },
  run: {
    missing: (many: number) => `${count(many, 'answer')} missing:`, incomplete: 'Not complete yet',
    estimating: 'Estimating the time…', time: (length: string) => `Estimated time on this computer: ${length}.`,
    seconds: 'a few seconds', about: (time: string) => `about ${time}`, between: (low: string, high: string) => `between ${low} and ${high}`,
    unknown: 'Nobody can tell yet how long this calculation will take: the ground starts dry, and everything depends on the water that comes in. You can stop it at any time.',
    run: 'Run', starting: 'Starting…', notes: (many: number) => `Notes (${many})`,
    ground: (size: string, cell: string, bed: boolean) => `${size}, cells of ${cell} m, ${bed ? 'river bed included' : 'river bed not included'}`,
    water: (flow: string, into: string, out: string, start: string) => `In ${into}: ${flow}. Out ${out}. ${start}.`, level: (out: string, level: string) => `${out}, level ${level}`,
    wet: (level: string) => `Water already there, up to ${level} m`,
    through: (width: string, edge: keyof typeof edges) => `through ${width} m on the ${edges[edge]} side`,
    roughness: (n: string, source: string) => `Manning ${n}, from “${source}”`,
    question: (time: string, depth: string, places: number) => `${time}, time above ${depth} m, ${count(places, 'place')}`,
  },
  result: {
    title: 'What happened at your places', reading: 'Reading the result…', edit: 'Change an answer and run again', notes: 'Notes', study: 'Study calculated: ', stale: 'Your answers have changed since this run. This result is for the study as it was.', legend: 'Highest depth at saved times', more: 'Curves and other maps',
    dry: 'Stayed dry.', highest: (depth: string, when: string) => `Highest depth ${depth}, ${when} after the start.`,
    most: (depth: string, note: string) => `Highest depth ${depth}. ${note}`,
    never: (depth: string) => `Never above ${depth} m.`, above: (depth: string, time: string) => `Above ${depth} m for ${time}.`,
    open: (depth: string, time: string) => `Above ${depth} m for at least ${time}: still above at the end.`,
    stopped: (time: string) => `The calculation stopped early, after ${time}.`, film: 'less than 0.01 m', metres: (value: string) => `${value} m`,
    caution: 'Experimental calculation, not for safety decisions: the highest depth can be too high where a steep wave hits a wall or meets slow water.',
  },
  refused: {
    number: 'Enter a number. Use a point for decimals, for example 12.5.', incomplete: (label: string) => `Not saved yet. Still to fill in: ${label}`, waiting: 'Not saved yet.',
    conflict: 'This answer was changed somewhere else. What you typed is not saved.', now: (saved?: string) => `The saved answer is now: ${saved ?? 'none'}.`, keep: 'Save mine', retry: 'Try again', drop: 'Discard mine',
    moved: 'The study has just changed. Check it, then run again.',
  },
}
