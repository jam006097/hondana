import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';

const LONGEST_FUNCTION = 24;
const MOST_BRANCHES = 7;
const NODE_TEST = { from: 'package', name: ['test'], package: 'node:test' };
const LOOSE = 'partialDeepStrictEqual';
const message = '余分な要素を見逃すので deepEqual で比べる';
const LOOSE_IMPORTS = ['node:assert', 'node:assert/strict'].map((name) => ({
  name,
  importNames: [LOOSE],
  message,
}));

export default defineConfig(
  { ignores: ['store-scripts/built/**', 'crates/**', 'dist/**'] },
  tseslint.configs.strictTypeChecked,
  tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: { parserOptions: { projectService: true } },
    linterOptions: { noInlineConfig: true },
    rules: {
      complexity: ['error', MOST_BRANCHES],
      'max-lines-per-function': ['error', LONGEST_FUNCTION],
      'no-restricted-properties': ['error', { property: LOOSE, message }],
      'no-restricted-imports': ['error', { paths: LOOSE_IMPORTS }],
      '@typescript-eslint/dot-notation': 'off',
      '@typescript-eslint/no-floating-promises': [
        'error',
        { allowForKnownSafeCalls: [NODE_TEST] },
      ],
    },
  },
  {
    files: ['e2e/harness.ts'],
    rules: { '@typescript-eslint/prefer-promise-reject-errors': 'off' },
  },
);
