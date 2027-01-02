import js from '@eslint/js'
import { defineConfig, globalIgnores } from 'eslint/config'
import tseslint from 'typescript-eslint'

export default defineConfig([
  globalIgnores(['dist/', 'src/generated/']),
  {
    files: ['**/*.mjs'],
    extends: [js.configs.recommended],
  },
  {
    files: ['**/*.ts', '**/*.tsx'],
    extends: [js.configs.recommended, tseslint.configs.recommended],
  },
  {
    // French puts a no-break space before some marks.
    files: ['src/lang/fr/*.ts', 'src/**/*.test.ts'],
    rules: { 'no-irregular-whitespace': ['error', { skipTemplates: true }] },
  },
])
