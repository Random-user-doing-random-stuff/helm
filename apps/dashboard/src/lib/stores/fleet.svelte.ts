// Fleet store — hydrated once from REST on auth, merged with live WS
// updates. Provides the shared snapshot the MissionStrip + StatusBar
// counts read from, so they show real state immediately instead of
// waiting for a status event (which only fires on state CHANGE).

import { helm, type Device } from '$lib/api/client';
import { live } from './live.svelte';

export type CartStatus = 'ok' | 'warn' | 'crit' | 'unk';

export type FleetCell = {
  id: string;
  hostname: string;
  status: CartStatus;
};

function carto(serverStatus: Device['status']): CartStatus {
  if (serverStatus === 'online') return 'ok';
  if (serverStatus === 'degraded') return 'warn';
  if (serverStatus === 'critical' || serverStatus === 'offline') return 'crit';
  return 'unk'; // pending / decommissioned
}

function cartoFromLive(s: ReturnType<(typeof live.statuses)[string]>): CartStatus {
  if (s === 'online') return 'ok';
  if (s === 'degraded') return 'warn';
  if (s === 'critical' || s === 'offline') return 'crit';
  return 'unk';
}

class FleetStore {
  /** Most-recent device list as returned by the REST endpoint, plus the
   *  rolled-in WS status overrides. Empty until first refresh resolves. */
  devices = $state<Device[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);

  async refresh() {
    this.loading = true;
    this.error = null;
    try {
      this.devices = await helm.listDevices();
    } catch (e) {
      // Stay empty + surface the error. The 401 hook on the api client
      // will have cleared the token already if that's the cause; the
      // layout's auth-change effect catches that and stops calling us.
      this.error = (e as Error).message;
      this.devices = [];
    } finally {
      this.loading = false;
    }
  }

  clear() {
    this.devices = [];
    this.error = null;
  }

  /** Cells for the MissionStrip — one per device, status reflects the
   *  most recent signal (WS override → REST status → unk fallback).
   *  Reading `live.statuses` inside the getter is enough to make this
   *  reactive — Svelte 5 tracks the access on each call. */
  get cells(): FleetCell[] {
    return this.devices.map((d) => {
      const liveStatus = live.statuses[d.id];
      const status: CartStatus = liveStatus ? cartoFromLive(liveStatus) : carto(d.status);
      return { id: d.id, hostname: d.hostname, status };
    });
  }

  /** Aggregate count by status — used by the StatusBar + MissionStrip. */
  get counts(): {
    ok: number;
    warn: number;
    crit: number;
    unk: number;
    total: number;
  } {
    const c = { ok: 0, warn: 0, crit: 0, unk: 0, total: 0 };
    for (const cell of this.cells) {
      c[cell.status]++;
      c.total++;
    }
    return c;
  }
}

export const fleet = new FleetStore();
