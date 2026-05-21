// Minimal API client. Replace with generated SDK once helm-sdk-ts is built.

export type Device = {
  id: string;
  hostname: string;
  status: 'pending' | 'online' | 'degraded' | 'critical' | 'offline' | 'decommissioned';
  last_seen_at: string | null;
  agent_version: string | null;
  tags: Record<string, string>;
};

export type Alert = {
  id: string;
  device_id: string;
  severity: 'info' | 'warn' | 'error' | 'critical';
  state: 'firing' | 'acknowledged' | 'resolved' | 'suppressed';
  title: string;
  trigger_value: number | null;
  fired_at: string;
  resolved_at: string | null;
};

export type AuditEntry = {
  id: number;
  actor_user_id: string | null;
  action: string;
  target_type: string | null;
  target_id: string | null;
  payload: Record<string, unknown>;
  created_at: string;
};

export type CommandHistory = {
  id: string;
  kind: string;
  status: 'pending' | 'dispatched' | 'acked' | 'running' | 'succeeded' | 'failed' | 'timeout' | 'cancelled';
  exit_code: number | null;
  created_at: string;
  completed_at: string | null;
};

export type MetricsSeries = {
  ts: number[]; // unix seconds
  cpu_pct: (number | null)[];
  mem_pct: (number | null)[];
  disk_pct: (number | null)[];
  temp_cpu_c: (number | null)[];
};

export type CommandKind =
  | 'reboot'
  | 'shutdown'
  | 'restart_service'
  | 'clear_tmp'
  | 'update_agent'
  | 'rotate_cert'
  | 'run_script'
  | 'collect_diagnostics';

export class HelmClient {
  constructor(
    private baseUrl: string = '/api/v1',
    private token: string | null = null
  ) {}

  setToken(t: string | null) {
    this.token = t;
  }

  private headers(): HeadersInit {
    const h: HeadersInit = { 'content-type': 'application/json' };
    if (this.token) h['authorization'] = `Bearer ${this.token}`;
    return h;
  }

  private async req<T>(path: string, init: RequestInit = {}): Promise<T> {
    const res = await fetch(`${this.baseUrl}${path}`, {
      ...init,
      headers: { ...this.headers(), ...(init.headers ?? {}) }
    });
    if (!res.ok) {
      const body = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(body.error ?? `${res.status} ${res.statusText}`);
    }
    return res.json() as Promise<T>;
  }

  async login(email: string, password: string, totp_code?: string) {
    return this.req<{ access_token: string; expires_in: number }>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password, totp_code })
    });
  }

  listDevices() { return this.req<Device[]>('/devices'); }
  getDevice(id: string) { return this.req<Device>(`/devices/${id}`); }

  getMetrics(id: string, windowMinutes = 60) {
    return this.req<MetricsSeries>(`/devices/${id}/metrics?window_minutes=${windowMinutes}`);
  }

  listCommands(id: string) {
    return this.req<CommandHistory[]>(`/devices/${id}/commands`);
  }

  issueCommand(id: string, kind: CommandKind, payload: Record<string, unknown> = {}, timeoutSeconds = 60) {
    return this.req<{ command_id: string; status: string }>(`/devices/${id}/commands`, {
      method: 'POST',
      body: JSON.stringify({ kind, payload, timeout_seconds: timeoutSeconds })
    });
  }

  listAlerts(limit = 100) {
    return this.req<Alert[]>(`/alerts?limit=${limit}`);
  }

  listAudit(limit = 100) {
    return this.req<AuditEntry[]>(`/audit?limit=${limit}`);
  }
}

export const helm = new HelmClient();
