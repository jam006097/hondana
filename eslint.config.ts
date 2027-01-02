import type { Linter } from 'eslint';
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

const OUTSIDE =
  'ストアの窓のプログラムは外部のコードを読み込まず、ストアと同じオリジン以外へ通信しない（ストアのログイン状態で動くため）';
const NO_STORAGE = 'ストアの窓のプログラムはCookieや保存領域に触れない';
const ANY_ORIGIN =
  "postMessage の送り先に '*' を使わない。アプリのオリジンを指定する";
const CALLED = (name: string) =>
  `:matches(CallExpression[callee.name="${name}"], ` +
  `CallExpression[callee.property.name="${name}"])`;
const FETCH = CALLED('fetch');
const ARGUMENT = '.arguments:first-child';
const FULL_URL = '/^https?:/';
const SCRIPT_TAG = '[value=/^script$/i]';
const URL_START = `TemplateElement:first-child[value.raw=${FULL_URL}]`;
const STORE_WINDOW_RULES: Linter.RulesRecord = {
  'no-eval': 'error',
  'no-implied-eval': 'error',
  'no-new-func': 'error',
  'no-restricted-globals': [
    'error',
    ...[
      'XMLHttpRequest',
      'WebSocket',
      'EventSource',
      'Function',
      'eval',
      'localStorage',
      'sessionStorage',
      'indexedDB',
    ].map((name) => ({
      name,
      message:
        name.endsWith('Storage') || name === 'indexedDB' ? NO_STORAGE : OUTSIDE,
    })),
  ],
  'no-restricted-properties': [
    'error',
    { property: LOOSE, message },
    { object: 'navigator', property: 'sendBeacon', message: OUTSIDE },
    { object: 'document', property: 'cookie', message: NO_STORAGE },
    { object: 'window', property: 'localStorage', message: NO_STORAGE },
    { object: 'window', property: 'sessionStorage', message: NO_STORAGE },
    { object: 'window', property: 'indexedDB', message: NO_STORAGE },
    { object: 'window', property: 'XMLHttpRequest', message: OUTSIDE },
    { object: 'window', property: 'WebSocket', message: OUTSIDE },
    { object: 'window', property: 'eval', message: OUTSIDE },
  ],
  'no-restricted-syntax': [
    'error',
    { selector: 'ImportExpression', message: OUTSIDE },
    {
      selector: `${CALLED('createElement')} > Literal${ARGUMENT}${SCRIPT_TAG}`,
      message: OUTSIDE,
    },
    {
      selector: `${FETCH} > Literal${ARGUMENT}[value=${FULL_URL}]`,
      message: OUTSIDE,
    },
    {
      selector: `${FETCH} > TemplateLiteral${ARGUMENT} > ${URL_START}`,
      message: OUTSIDE,
    },
    {
      selector: `${CALLED('postMessage')} > Literal.arguments[value="*"]`,
      message: ANY_ORIGIN,
    },
  ],
};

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
    files: ['store-scripts/**/*.ts'],
    ignores: ['store-scripts/**/*.test.ts'],
    rules: STORE_WINDOW_RULES,
  },
  {
    files: ['e2e/harness.ts'],
    rules: { '@typescript-eslint/prefer-promise-reject-errors': 'off' },
  },
);
