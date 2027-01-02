export const home = {
  title: 'Hydraulic studies', intro: 'Open a local study, explore an example, or inspect a recorded 2D run.',
  create: 'New study', opening: 'Opening…', open: 'Open study file',
  examplesTitle: 'Example studies', examplesIntro: 'Explore the terrain and inputs for each example.', offline: 'Available offline',
  loadingExamples: 'Loading examples…', examplesFailed: 'Could not load examples', openExample: 'Open example',
  softwareTest: 'Software test', synthetic: 'Synthetic hydraulics',
  /** By the identifier of each example. */
  examples: {
    bridge: { title: 'Fictional bridge flood', description: 'Explore a rise in incoming flow through an invented channel with a bridge probe.' },
    'fictional-wave': { title: 'Fictional dam-break wave', description: 'Follow a water release over a small synthetic valley. Offline exercise.' },
    'lake-at-rest': { title: 'Lake at rest', description: 'Inspect a stationary water surface over uneven synthetic terrain. Offline example.' },
    'dummy-signal': { title: 'Synthetic grid', description: 'Check the software execution chain with dummy fields. Offline software diagnostic.' },
  },
  reyranTitle: 'Fictional Reyran gorge exercise',
  reyranIntro: 'A fictional release over present-day terrain. Open a prepared Reyran study JSON from your computer.',
  reyranOpen: 'Open prepared Reyran study',
  reyranFile: 'Choose a prepared Reyran baseline or rougher file that matches the example manifest. Use Open study file for an edited study.',
  savedTitle: 'Saved studies', savedIntro: 'Reopen a study saved by this local server.', loadingSaved: 'Loading saved studies…',
  savedFailed: 'Could not load saved studies', savedNone: 'No saved studies', savedNoneHint: 'Create a study or open a JSON study file to add it here.',
  notOpened: (file: string) => `Could not open ${file}.`,
  wrongFile: 'Check that the file is a HydroFlow study JSON. Correct the reported issue or choose another file.',
}
