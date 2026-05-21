import { beforeEach, describe, expect, it } from 'vitest';
import { ThemeStore } from './theme.svelte';

// The exported `theme` singleton constructs once at import time. To test the
// constructor-time behavior cleanly, we instantiate ThemeStore directly per
// test with localStorage and the html attribute reset to a known state.
describe('ThemeStore', () => {
  beforeEach(() => {
    localStorage.clear();
    document.documentElement.removeAttribute('data-theme');
  });

  it('defaults to system when nothing is stored', () => {
    const store = new ThemeStore();
    expect(store.current).toBe('system');
    expect(document.documentElement.getAttribute('data-theme')).toBe('system');
  });

  it('restores a previously stored preference', () => {
    localStorage.setItem('helm.theme', 'dark');
    const store = new ThemeStore();
    expect(store.current).toBe('dark');
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
  });

  it('persists changes to localStorage and applies the attribute', () => {
    const store = new ThemeStore();
    store.set('light');
    expect(localStorage.getItem('helm.theme')).toBe('light');
    expect(document.documentElement.getAttribute('data-theme')).toBe('light');
  });

  it('ignores rubbish stored values', () => {
    localStorage.setItem('helm.theme', 'sepia');
    const store = new ThemeStore();
    expect(store.current).toBe('system');
  });
});
