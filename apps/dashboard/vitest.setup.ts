import '@testing-library/jest-dom/vitest';

// jsdom doesn't ship matchMedia; theme.svelte.ts checks prefers-color-scheme,
// and component tests rely on it via CSS @media. Provide a minimal stub.
if (typeof window !== 'undefined' && !window.matchMedia) {
  // @ts-expect-error – assigning to window for the test environment
  window.matchMedia = (query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  });
}

// Polyfill randomUUID for environments older than jsdom 25.
if (typeof crypto !== 'undefined' && !('randomUUID' in crypto)) {
  // @ts-expect-error – test-only polyfill
  crypto.randomUUID = () =>
    'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
      const r = (Math.random() * 16) | 0;
      const v = c === 'x' ? r : (r & 0x3) | 0x8;
      return v.toString(16);
    });
}
