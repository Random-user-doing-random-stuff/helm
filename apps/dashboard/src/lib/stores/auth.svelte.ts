// Auth state as a runes-based store.
import { helm } from '$lib/api/client';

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
}

export const auth = new AuthStore();
