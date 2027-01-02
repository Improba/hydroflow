import type { Texts } from '../index.ts'
import { draft } from './draft.ts'
import { server } from './server.ts'
import { shell } from './shell.ts'

/** A text missing here stops the compilation. */
export const fr: Texts = { shell, draft, server }
