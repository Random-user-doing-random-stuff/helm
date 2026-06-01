import '@testing-library/jest-dom/vitest';

// On Node 22+ the global `localStorage` identifier resolves to Node's
// experimental Web Storage, which is `undefined` unless the process is started
// with `--localstorage-file`. That shadows jsdom's `window.localStorage`, so a
// bare `localStorage` reference (used by the stores and their tests) reads as
// undefined. Install a minimal in-memory Storage so persistence behaves like a
// browser. Defined on both globalThis and window so every reference agrees.
{
  const current = (globalThis as { localStorage?: Storage }).localStorage;
  if (!current || typeof current.getItem !== 'function') {
    const store = new Map<string, string>();
    const mem: Storage = {
      get length() {
        return store.size;
      },
      clear: () => store.clear(),
      getItem: (k) => (store.has(k) ? store.get(k)! : null),
      key: (i) => Array.from(store.keys())[i] ?? null,
      removeItem: (k) => void store.delete(k),
      setItem: (k, v) => void store.set(k, String(v)),
    };
    Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: mem });
    if (typeof window !== 'undefined') {
      Object.defineProperty(window, 'localStorage', { configurable: true, value: mem });
    }
  }
}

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
