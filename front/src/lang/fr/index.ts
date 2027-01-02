import type { Texts } from '../index.ts'
import { common } from './common.ts'
import { comparison } from './comparison.ts'
import { conditions } from './conditions.ts'
import { draft } from './draft.ts'
import { home } from './home.ts'
import { map } from './map.ts'
import { prepare } from './prepare.ts'
import { results } from './results.ts'
import { runs } from './runs.ts'
import { server } from './server.ts'
import { shell } from './shell.ts'
import { terrain } from './terrain.ts'
import { workspace } from './workspace.ts'

/** A text missing here stops the compilation. */
export const fr: Texts = { common, comparison, conditions, draft, home, map, prepare, results, runs, server, shell, terrain, workspace }
