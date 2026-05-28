// Accent palette toggle. Writes <html data-accent="..."> so the cartography
// CSS rules in tokens/colors.css resolve to the picked hue. Persisted in
// localStorage so the choice survives reloads.

export type Accent = 'lime' | 'azur' | 'ambr' | 'cor';

const STORAGE_KEY = 'helm.accent';
const VALID: ReadonlySet<Accent> = new Set(['lime', 'azur', 'ambr', 'cor']);

function read(): Accent {
  if (typeof localStorage === 'undefined') return 'lime';
  const raw = localStorage.getItem(STORAGE_KEY);
  return raw && VALID.has(raw as Accent) ? (raw as Accent) : 'lime';
}

class AccentStore {
  current = $state<Accent>('lime');

  constructor() {
    if (typeof document === 'undefined') return;
    this.current = read();
    // Apply on construction so first paint matches the persisted choice.
    document.documentElement.setAttribute('data-accent', this.current);
  }

  set(a: Accent) {
    if (!VALID.has(a)) return;
    this.current = a;
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-accent', a);
      try {
        localStorage.setItem(STORAGE_KEY, a);
      } catch {
        // localStorage might be disabled — fail silently, the in-memory
        // value still applies for the session.
      }
    }
  }
}

export const accent = new AccentStore();
