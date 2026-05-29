import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import ts from 'typescript-eslint';
import svelteConfig from './svelte.config.js';

// Flat config (ESLint 9/10 — the legacy .eslintrc format is gone). Stack:
// @eslint/js + typescript-eslint (non-type-checked: fast, no project graph) +
// eslint-plugin-svelte v3, with prettier last to switch off layout rules that
// would fight `prettier --check`.
export default ts.config(
  {
    // Global ignores (a config block with only `ignores` applies repo-wide).
    ignores: [
      '.svelte-kit/',
      'build/',
      'dist/',
      'coverage/',
      'playwright-report/',
      'test-results/',
    ],
  },
  js.configs.recommended,
  ...ts.configs.recommended,
  ...svelte.configs.recommended,
  {
    languageOptions: {
      globals: {
        ...globals.browser,
        ...globals.node,
        // Compile-time constant injected by Vite's `define` (see vite.config.ts).
        __APP_VERSION__: 'readonly',
      },
    },
    rules: {
      // Allow deliberately-unused identifiers when prefixed with `_`
      // (destructure rest, intentionally-ignored callback args, etc.).
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrorsIgnorePattern: '^_' },
      ],
      // Off: this rule enforces SvelteKit's `resolve()` on every internal
      // link/goto to keep navigation base-path-safe. Helm is served at the
      // root with no base path, so it's pure churn with no correctness gain.
      // Revisit if we ever deploy under a sub-path.
      'svelte/no-navigation-without-resolve': 'off',
      // Allow template-literal mustaches whose only content is an escape
      // sequence (e.g. a multi-line `\n` placeholder) — those aren't useless.
      'svelte/no-useless-mustaches': ['error', { ignoreStringEscape: true }],
    },
  },
  {
    // Parse <script lang="ts"> in .svelte (and .svelte.ts/.js runes modules)
    // with the TS parser, and hand the svelte config to the parser so it
    // understands runes + the $lib alias.
    files: ['**/*.svelte', '**/*.svelte.ts', '**/*.svelte.js'],
    languageOptions: {
      parserOptions: {
        parser: ts.parser,
        extraFileExtensions: ['.svelte'],
        svelteConfig,
      },
    },
  },
  ...svelte.configs.prettier,
);
