import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const isTest = !!process.env.VITEST;

export default defineConfig({
  plugins: [sveltekit()],
  server: {
    port: 5173,
    proxy: {
      '/api': 'http://localhost:8080',
      '/ws': { target: 'ws://localhost:8080', ws: true }
    }
  },
  // Under Vitest we need the browser export condition so Svelte 5's client
  // mount() is resolved instead of the SSR shim.
  resolve: isTest ? { conditions: ['browser'] } : undefined,
  test: {
    include: ['src/**/*.{test,spec}.{js,ts}'],
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./vitest.setup.ts']
  }
});
