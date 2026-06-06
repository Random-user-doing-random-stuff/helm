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
  status:
    | 'pending'
    | 'dispatched'
    | 'acked'
    | 'running'
    | 'succeeded'
    | 'failed'
    | 'timeout'
    | 'cancelled';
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

export type AgentRelease = {
  version: string;
  arch: string;
  sha256: string;
  size_bytes: number;
  created_at: string;
};

export class HelmClient {
  constructor(
    private baseUrl: string = '/api/v1',
    private token: string | null = null,
  ) {}

  setToken(t: string | null) {
    this.token = t;
  }

  private headers(): HeadersInit {
    const h: HeadersInit = { 'content-type': 'application/json' };
    if (this.token) h['authorization'] = `Bearer ${this.token}`;
    return h;
  }

  /**
   * Optional listener for 401 responses. The auth store wires this up so a
   * stale / expired token gets cleared automatically — that way the
   * layout's reactive guard sees `auth.isAuthenticated === false` and
   * redirects to /login, instead of every caller having to handle 401
   * themselves.
   *
   * The client itself stays decoupled from the auth store; this avoids a
   * circular import (auth imports helm, helm would import auth → cycle).
   */
  private onUnauthorized: (() => void) | null = null;

  setUnauthorizedHandler(fn: (() => void) | null) {
    this.onUnauthorized = fn;
  }

  private async req<T>(path: string, init: RequestInit = {}): Promise<T> {
    // Fast-fail when there's no session token, so an unauthenticated user
    // who lands on a protected route doesn't spawn a stream of 401s while
    // the layout's redirect effect is still resolving.
    if (!this.token && !path.startsWith('/auth/')) {
      throw new Error('not authenticated');
    }
    const res = await fetch(`${this.baseUrl}${path}`, {
      ...init,
      headers: { ...this.headers(), ...(init.headers ?? {}) },
    });
    if (!res.ok) {
      // 401 outside the auth endpoints: the token is bad/expired. Notify the
      // hook (auth store clears the token → layout redirects to /login).
      // A 403 is different — the session is valid, the user just lacks the
      // permission for this action. Clearing the token there would wrongly
      // log the user out of an authorization failure, so we leave the
      // session intact and let the caller surface the error.
      if (res.status === 401 && !path.startsWith('/auth/')) {
        this.onUnauthorized?.();
      }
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
      body: JSON.stringify({ email, password, totp_code }),
    });
  }

  listDevices() {
    return this.req<Device[]>('/devices');
  }
  getDevice(id: string) {
    return this.req<Device>(`/devices/${id}`);
  }

  getMetrics(id: string, windowMinutes = 60) {
    return this.req<MetricsSeries>(`/devices/${id}/metrics?window_minutes=${windowMinutes}`);
  }

  listCommands(id: string) {
    return this.req<CommandHistory[]>(`/devices/${id}/commands`);
  }

  listAgentReleases() {
    return this.req<AgentRelease[]>('/agent-releases');
  }

  issueCommand(
    id: string,
    kind: CommandKind,
    payload: Record<string, unknown> = {},
    timeoutSeconds = 60,
  ) {
    return this.req<{ command_id: string; status: string }>(`/devices/${id}/commands`, {
      method: 'POST',
      body: JSON.stringify({
        kind,
        payload,
        timeout_seconds: timeoutSeconds,
      }),
    });
  }

  bulkCommand(
    deviceIds: string[],
    kind: CommandKind,
    payload: Record<string, unknown> = {},
    timeoutSeconds = 60,
  ) {
    return this.req<BulkCommandResp>('/commands/bulk', {
      method: 'POST',
      body: JSON.stringify({
        device_ids: deviceIds,
        kind,
        payload,
        timeout_seconds: timeoutSeconds,
      }),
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
      body: JSON.stringify(input),
    });
  }
  updateAlertRule(id: string, input: AlertRuleInput) {
    return this.req<AlertRule>(`/alert-rules/${id}`, {
      method: 'PUT',
      body: JSON.stringify(input),
    });
  }
  deleteAlertRule(id: string) {
    return this.req<void>(`/alert-rules/${id}`, { method: 'DELETE' });
  }
  setAlertRuleEnabled(id: string, enabled: boolean) {
    return this.req<void>(`/alert-rules/${id}/enabled`, {
      method: 'PATCH',
      body: JSON.stringify({ enabled }),
    });
  }

  // ── TOTP ──

  totpStatus() {
    return this.req<{ enabled: boolean; pending: boolean }>('/security/totp/status');
  }
  totpSetup() {
    return this.req<{ provisioning_url: string; qr_png_base64: string }>('/security/totp/setup', {
      method: 'POST',
    });
  }
  totpEnable(code: string) {
    return this.req<void>('/security/totp/enable', {
      method: 'POST',
      body: JSON.stringify({ code }),
    });
  }
  totpDisable(password: string, code: string) {
    return this.req<void>('/security/totp/disable', {
      method: 'POST',
      body: JSON.stringify({ password, code }),
    });
  }

  // ── Tenants ──

  currentTenant() {
    return this.req<Tenant>('/tenants/me');
  }

  // ── Users ──

  listUsers() {
    return this.req<User[]>('/users');
  }
  /** The caller's own user row. Any authenticated role can call this. */
  currentUser() {
    return this.req<User>('/users/me');
  }
  inviteUser(input: InviteUserInput) {
    return this.req<User>('/users', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }
  setUserRole(id: string, role: User['role']) {
    return this.req<User>(`/users/${id}/role`, {
      method: 'PATCH',
      body: JSON.stringify({ role }),
    });
  }
  deactivateUser(id: string) {
    return this.req<void>(`/users/${id}`, { method: 'DELETE' });
  }
  reactivateUser(id: string) {
    return this.req<User>(`/users/${id}/reactivate`, { method: 'POST' });
  }
  resetUserPassword(id: string, password: string) {
    return this.req<void>(`/users/${id}/password`, {
      method: 'POST',
      body: JSON.stringify({ password }),
    });
  }

  // ── Scripts ──

  listScripts(includeArchived = false) {
    const q = includeArchived ? '?include_archived=true' : '';
    return this.req<Script[]>(`/scripts${q}`);
  }
  getScript(id: string) {
    return this.req<Script>(`/scripts/${id}`);
  }
  createScript(input: ScriptInput) {
    return this.req<Script>('/scripts', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }
  updateScript(id: string, input: ScriptInput) {
    return this.req<Script>(`/scripts/${id}`, {
      method: 'PUT',
      body: JSON.stringify(input),
    });
  }
  archiveScript(id: string) {
    return this.req<void>(`/scripts/${id}`, { method: 'DELETE' });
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

export type BulkCommandResp = {
  queued: number;
  failed: number;
  results: { device_id: string; command_id?: string; error?: string }[];
};

export type Tenant = {
  id: string;
  slug: string;
  name: string;
  plan: string;
  max_devices: number;
  device_count: number;
  created_at: string;
};

export type UserRole = 'viewer' | 'operator' | 'admin' | 'owner';

export type User = {
  id: string;
  email: string;
  full_name: string | null;
  role: UserRole;
  totp_enabled: boolean;
  last_login_at: string | null;
  failed_logins: number;
  locked_until: string | null;
  created_at: string;
  deactivated_at: string | null;
};

export type InviteUserInput = {
  email: string;
  full_name?: string | null;
  role: UserRole;
  password: string;
};

export type Script = {
  id: string;
  name: string;
  description: string | null;
  /** Hex-encoded SHA-256 of `content`. */
  content_hash: string;
  content: string;
  interpreter: string;
  timeout_seconds: number;
  created_at: string;
  archived_at: string | null;
};

export type ScriptInput = {
  name: string;
  description?: string | null;
  content: string;
  interpreter: string;
  timeout_seconds: number;
};

export const helm = new HelmClient();
