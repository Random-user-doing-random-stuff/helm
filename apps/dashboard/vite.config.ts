import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';
import pkg from './package.json' with { type: 'json' };

const isTest = !!process.env.VITEST;

export default defineConfig({
  // SvelteKit 3 takes its config here (svelte.config.js is no longer read).
  // `$lib` -> src/lib is built in, so no alias is needed.
  plugins: [sveltekit({ adapter: adapter(), preprocess: vitePreprocess() })],
  // Compile-time substitution so `__APP_VERSION__` resolves to the
  // current package.json version. Used by the rail footer stamp; keeps
  // the version we ship in sync with what's tagged.
  define: {
    __APP_VERSION__: JSON.stringify(pkg.version),
  },
  server: {
    port: 5173,
    proxy: {
      '/api': 'http://localhost:8080',
      '/ws': { target: 'ws://localhost:8080', ws: true },
    },
  },
  // Under Vitest we need the browser export condition so Svelte 5's client
  // mount() is resolved instead of the SSR shim.
  resolve: isTest ? { conditions: ['browser'] } : undefined,
  test: {
    include: ['src/**/*.{test,spec}.{js,ts}'],
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./vitest.setup.ts'],
  },
});
