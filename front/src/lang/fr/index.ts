import type { Texts } from '../index.ts'
import { common } from './common.ts'
import { comparison } from './comparison.ts'
import { draft } from './draft.ts'
import { home } from './home.ts'
import { map } from './map.ts'
import { results } from './results.ts'
import { runs } from './runs.ts'
import { server } from './server.ts'
import { shell } from './shell.ts'
import { workspace } from './workspace.ts'

/** A text missing here stops the compilation. */
export const fr: Texts = { common, comparison, draft, home, map, results, runs, server, shell, workspace }
