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
  stdout: string | null;
  stderr: string | null;
  error_message: string | null;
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
    // 204 No Content (DELETE / PATCH-no-body) → don't try to parse JSON.
    if (res.status === 204 || res.headers.get('content-length') === '0') {
      return undefined as T;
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

  // ── Alert rules CRUD ──

  listAlertRules() {
    return this.req<AlertRule[]>('/alert-rules');
  }
  getAlertRule(id: string) {
    return this.req<AlertRule>(`/alert-rules/${id}`);
  }
  createAlertRule(input: AlertRuleInput) {
    return this.req<AlertRule>('/alert-rules', {
      method: 'POST',
      body: JSON.stringify(input)
    });
  }
  updateAlertRule(id: string, input: AlertRuleInput) {
    return this.req<AlertRule>(`/alert-rules/${id}`, {
      method: 'PUT',
      body: JSON.stringify(input)
    });
  }
  deleteAlertRule(id: string) {
    return this.req<void>(`/alert-rules/${id}`, { method: 'DELETE' });
  }
  setAlertRuleEnabled(id: string, enabled: boolean) {
    return this.req<void>(`/alert-rules/${id}/enabled`, {
      method: 'PATCH',
      body: JSON.stringify({ enabled })
    });
  }

  // ── TOTP ──

  totpStatus() {
    return this.req<{ enabled: boolean; pending: boolean }>('/security/totp/status');
  }
  totpSetup() {
    return this.req<{ provisioning_url: string; qr_png_base64: string }>(
      '/security/totp/setup',
      { method: 'POST' }
    );
  }
  totpEnable(code: string) {
    return this.req<void>('/security/totp/enable', {
      method: 'POST',
      body: JSON.stringify({ code })
    });
  }
  totpDisable(password: string, code: string) {
    return this.req<void>('/security/totp/disable', {
      method: 'POST',
      body: JSON.stringify({ password, code })
    });
  }
}

export type AlertRule = {
  id: string;
  name: string;
  description: string | null;
  enabled: boolean;
  metric: 'cpu_pct' | 'mem_pct' | 'disk_pct' | 'temp_cpu_c';
  operator: '>' | '>=' | '<' | '<=' | '==';
  threshold: number;
  window_seconds: number;
  severity: 'info' | 'warn' | 'error' | 'critical';
  selector: Record<string, unknown>;
  created_at: string;
  updated_at: string;
};

export type AlertRuleInput = Omit<AlertRule, 'id' | 'created_at' | 'updated_at'>;

export const helm = new HelmClient();
