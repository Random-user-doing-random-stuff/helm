// Minimal API client. Replace with generated SDK once helm-sdk-ts is built.

export type Device = {
  id: string;
  hostname: string;
  status: 'pending' | 'online' | 'degraded' | 'critical' | 'offline' | 'decommissioned';
  last_seen_at: string | null;
  agent_version: string | null;
  tags: Record<string, string>;
};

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

  async login(email: string, password: string, totp_code?: string) {
    const res = await fetch(`${this.baseUrl}/auth/login`, {
      method: 'POST',
      headers: this.headers(),
      body: JSON.stringify({ email, password, totp_code })
    });
    if (!res.ok) throw new Error(`login failed: ${res.status}`);
    return res.json() as Promise<{ access_token: string; expires_in: number }>;
  }

  async listDevices(): Promise<Device[]> {
    const res = await fetch(`${this.baseUrl}/devices`, { headers: this.headers() });
    if (!res.ok) throw new Error(`devices failed: ${res.status}`);
    return res.json();
  }

  async getDevice(id: string): Promise<Device> {
    const res = await fetch(`${this.baseUrl}/devices/${id}`, { headers: this.headers() });
    if (!res.ok) throw new Error(`device failed: ${res.status}`);
    return res.json();
  }
}

export const helm = new HelmClient();
