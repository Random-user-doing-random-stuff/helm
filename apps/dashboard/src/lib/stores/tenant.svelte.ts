// Active tenant fetched once on app boot. Used by chrome (TopBar crumbs,
// StatusBar `TNT:...`) and by the Settings page. Reactive — refreshes on
// auth.token change.

import { helm, type Tenant } from '#lib/api/client';

class TenantStore {
  current = $state<Tenant | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);

  async refresh() {
    this.loading = true;
    this.error = null;
    try {
      this.current = await helm.currentTenant();
    } catch (e) {
      this.error = (e as Error).message;
      this.current = null;
    } finally {
      this.loading = false;
    }
  }

  clear() {
    this.current = null;
    this.error = null;
  }
}

export const tenant = new TenantStore();
