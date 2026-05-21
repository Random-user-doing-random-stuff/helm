// Theme preference: 'light' | 'dark' | 'system'. Persisted in localStorage.
// Applied by setting `data-theme` on <html>.

export type Theme = 'light' | 'dark' | 'system';

export class ThemeStore {
  current = $state<Theme>('system');

  constructor() {
    if (typeof localStorage !== 'undefined') {
      const stored = localStorage.getItem('helm.theme') as Theme | null;
      if (stored === 'light' || stored === 'dark' || stored === 'system') {
        this.current = stored;
      }
      this.apply();
    }
  }

  set(t: Theme) {
    this.current = t;
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem('helm.theme', t);
    }
    this.apply();
  }

  private apply() {
    if (typeof document === 'undefined') return;
    document.documentElement.setAttribute('data-theme', this.current);
  }
}

export const theme = new ThemeStore();
