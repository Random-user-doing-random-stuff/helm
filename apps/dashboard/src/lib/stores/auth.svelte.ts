// Auth state as a runes-based store.
import { helm } from '#lib/api/client';

class AuthStore {
  token = $state<string | null>(null);

  constructor() {
    if (typeof localStorage !== 'undefined') {
      const t = localStorage.getItem('helm.token');
      if (t) {
        this.token = t;
        helm.setToken(t);
      }
    }
    // Whenever the API client sees a 401/403 outside the auth endpoints,
    // clear the token here. That flips `auth.isAuthenticated` false and
    // the layout's redirect-effect bounces the user to /login. Avoids the
    // failure mode where a stale token kept us looping requests.
    helm.setUnauthorizedHandler(() => {
      if (this.token) this.setToken(null);
    });
  }

  setToken(t: string | null) {
    this.token = t;
    helm.setToken(t);
    if (typeof localStorage !== 'undefined') {
      if (t) localStorage.setItem('helm.token', t);
      else localStorage.removeItem('helm.token');
    }
  }

  get isAuthenticated() {
    return this.token !== null;
  }

  /** Decoded JWT subject (user id). `null` if the token is missing or malformed. */
  get userId(): string | null {
    if (!this.token) return null;
    try {
      const [, payload] = this.token.split('.');
      // Browser-safe base64url → base64.
      const b64 = payload.replace(/-/g, '+').replace(/_/g, '/');
      const json = JSON.parse(atob(b64.padEnd(b64.length + ((4 - (b64.length % 4)) % 4), '=')));
      return (json.sub as string) ?? null;
    } catch {
      return null;
    }
  }

  /** Role claim from the JWT (lowercase: viewer/operator/admin/owner). */
  get role(): string | null {
    if (!this.token) return null;
    try {
      const [, payload] = this.token.split('.');
      const b64 = payload.replace(/-/g, '+').replace(/_/g, '/');
      const json = JSON.parse(atob(b64.padEnd(b64.length + ((4 - (b64.length % 4)) % 4), '=')));
      return (json.role as string) ?? null;
    } catch {
      return null;
    }
  }
}

export const auth = new AuthStore();
