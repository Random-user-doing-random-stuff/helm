// Live event stream from the server. Subscribes to /ws with the JWT token.

import { auth } from './auth.svelte';

export type LiveMetric = {
  type: 'metric';
  device_id: string;
  cpu_pct: number | null;
  mem_pct: number | null;
  ts: number;
};

export type LiveStatus = {
  type: 'status';
  device_id: string;
  status: 'online' | 'degraded' | 'critical' | 'offline';
};

export type LiveAlert = {
  type: 'alert';
  alert_id: string;
  severity: 'info' | 'warn' | 'error' | 'critical';
};

export type LiveEvent = LiveMetric | LiveStatus | LiveAlert;

type DeviceMetrics = {
  cpu: number | null;
  mem: number | null;
  ts: number;
};

class LiveStore {
  connected = $state(false);
  metrics = $state<Record<string, DeviceMetrics>>({});
  statuses = $state<Record<string, LiveStatus['status']>>({});
  alerts = $state<LiveAlert[]>([]);
  /** ms since-epoch of the most recent inbound event. `0` until first
   *  message. Used by the StatusBar to render real stream freshness
   *  ("LAT 1s" / "LAT 14s") instead of a fake `LAT 14MS`. */
  lastEventAt = $state(0);

  private ws: WebSocket | null = null;
  private retry = 1000;
  private closed = false;

  start() {
    if (typeof window === 'undefined') return;
    if (this.ws) return;
    this.closed = false;
    this.connect();
  }

  stop() {
    this.closed = true;
    this.ws?.close();
    this.ws = null;
    this.connected = false;
  }

  private connect() {
    const token = auth.token;
    if (!token) {
      // No token → don't connect. The layout's auth-change effect calls
      // `live.start()` once the user is signed in, so polling here just
      // produces request spam on /login.
      return;
    }

    // The dev server proxies /ws to ws://localhost:8080 (see vite.config.ts).
    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const url = `${proto}//${window.location.host}/ws?token=${encodeURIComponent(token)}`;

    const ws = new WebSocket(url);
    this.ws = ws;

    ws.onopen = () => {
      this.connected = true;
      this.retry = 1000;
    };

    ws.onmessage = (e) => {
      try {
        const evt = JSON.parse(e.data as string) as LiveEvent;
        this.apply(evt);
      } catch {
        // ignore malformed
      }
    };

    ws.onclose = () => {
      this.connected = false;
      this.ws = null;
      if (this.closed) return;
      // Reconnect with exponential backoff up to 30s.
      setTimeout(() => this.connect(), this.retry);
      this.retry = Math.min(this.retry * 2, 30_000);
    };

    ws.onerror = () => {
      // onclose will follow.
    };
  }

  private apply(evt: LiveEvent) {
    this.lastEventAt = Date.now();
    if (evt.type === 'metric') {
      this.metrics[evt.device_id] = {
        cpu: evt.cpu_pct,
        mem: evt.mem_pct,
        ts: evt.ts,
      };
    } else if (evt.type === 'status') {
      this.statuses[evt.device_id] = evt.status;
    } else if (evt.type === 'alert') {
      // Keep the last 20.
      this.alerts = [evt, ...this.alerts].slice(0, 20);
    }
  }
}

export const live = new LiveStore();
