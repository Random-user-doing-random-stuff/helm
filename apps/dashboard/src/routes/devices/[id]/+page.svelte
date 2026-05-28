<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import {
    helm,
    type Device,
    type MetricsSeries,
    type CommandHistory,
    type CommandKind
  } from '$lib/api/client';
  import { live } from '$lib/stores/live.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import Divider from '$lib/components/Divider.svelte';
  import Sparkline from '$lib/components/Sparkline.svelte';
  import MetricBar from '$lib/components/MetricBar.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import Button from '$lib/components/Button.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import {
    ChevronRight, RefreshCw, HardDrive, Trash2, Power, PowerOff, Search
  } from '@lucide/svelte';

  // ─────────────────────────────────────────────────────────────────
  // State + load
  // ─────────────────────────────────────────────────────────────────
  let device = $state<Device | null>(null);
  let series = $state<MetricsSeries | null>(null);
  let commands = $state<CommandHistory[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let windowMinutes = $state(60);

  type Tab = 'overview' | 'commands' | 'info';
  let tab = $state<Tab>('overview');

  // Command confirm flow.
  let confirmOpen = $state(false);
  let pendingKind = $state<CommandKind | null>(null);
  let pendingLabel = $state('');
  let destructiveCmd = $state(false);

  // Command table state.
  let cmdStatusFilter = $state('');
  let cmdKindFilter = $state('');
  let cmdQuery = $state('');
  let expanded = $state<Record<string, boolean>>({});

  const deviceId = $derived($page.params.id);

  async function refresh() {
    try {
      const [d, m, cs] = await Promise.all([
        helm.getDevice(deviceId),
        helm.getMetrics(deviceId, windowMinutes),
        helm.listCommands(deviceId)
      ]);
      device = d;
      series = m;
      commands = cs;
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  }

  onMount(refresh);

  $effect(() => {
    if (!device) return;
    const win = windowMinutes;
    helm.getMetrics(deviceId, win).then((s) => (series = s)).catch(() => {});
  });

  // ─────────────────────────────────────────────────────────────────
  // Live metrics + tones
  // ─────────────────────────────────────────────────────────────────
  const liveCpu = $derived(live.metrics[deviceId]?.cpu ?? null);
  const liveMem = $derived(live.metrics[deviceId]?.mem ?? null);

  // Last sample from the metrics window for disk/temp (no live ws field
  // for these yet — they come from the time-series alone).
  const lastDisk = $derived.by(() => {
    const arr = series?.disk_pct;
    if (!arr || arr.length === 0) return null;
    for (let i = arr.length - 1; i >= 0; i--) if (arr[i] != null) return arr[i];
    return null;
  });
  const lastTemp = $derived.by(() => {
    const arr = series?.temp_cpu_c;
    if (!arr || arr.length === 0) return null;
    for (let i = arr.length - 1; i >= 0; i--) if (arr[i] != null) return arr[i];
    return null;
  });

  function tone(v: number | null | undefined, kind: 'cpu' | 'mem' | 'disk' | 'temp' = 'cpu'): 'ok' | 'warn' | 'crit' {
    if (v == null) return 'ok';
    if (kind === 'temp') return v > 75 ? 'crit' : v > 60 ? 'warn' : 'ok';
    return v > 80 ? 'crit' : v > 60 ? 'warn' : 'ok';
  }

  function cartoStatus(s: string): 'ok' | 'warn' | 'crit' | 'unk' {
    const eff = live.statuses[deviceId] ?? s;
    if (eff === 'online') return 'ok';
    if (eff === 'degraded') return 'warn';
    if (eff === 'critical' || eff === 'offline') return 'crit';
    return 'unk';
  }

  function dotStatus(s: 'ok' | 'warn' | 'crit' | 'unk'): 'online' | 'degraded' | 'critical' | 'unknown' {
    return s === 'ok' ? 'online' : s === 'warn' ? 'degraded' : s === 'crit' ? 'critical' : 'unknown';
  }

  function statusLabel(s: 'ok' | 'warn' | 'crit' | 'unk'): string {
    return s === 'ok' ? 'Online' : s === 'warn' ? 'Degraded' : s === 'crit' ? 'Offline' : 'Unknown';
  }

  function statusBadgeTone(s: 'ok' | 'warn' | 'crit' | 'unk'): 'success' | 'warn' | 'danger' | 'neutral' {
    return s === 'ok' ? 'success' : s === 'warn' ? 'warn' : s === 'crit' ? 'danger' : 'neutral';
  }

  // Compress the (potentially null-laced) metrics array down to the dense
  // sample series the sparkline wants. For a fully empty window we pass
  // an empty array and Sparkline draws its axis frame only.
  function denseSeries(arr: (number | null)[] | undefined): number[] {
    if (!arr) return [];
    return arr.filter((v): v is number => v != null);
  }

  // ─────────────────────────────────────────────────────────────────
  // Commands
  // ─────────────────────────────────────────────────────────────────
  const COMMANDS: { kind: CommandKind; label: string; destructive: boolean; icon: typeof RefreshCw; desc: string }[] = [
    { kind: 'clear_tmp',          label: 'Clear /tmp',          destructive: false, icon: Trash2,    desc: 'Free workspace' },
    { kind: 'collect_diagnostics',label: 'Collect diagnostics', destructive: false, icon: HardDrive, desc: 'Tarball logs' },
    { kind: 'restart_service',    label: 'Restart service',     destructive: false, icon: RefreshCw, desc: 'Re-push config' },
    { kind: 'reboot',             label: 'Reboot',              destructive: true,  icon: Power,     desc: 'Drops SSH sessions' },
    { kind: 'shutdown',           label: 'Shutdown',            destructive: true,  icon: PowerOff,  desc: 'Manual restart needed' }
  ];

  const filteredCommands = $derived.by(() => {
    const q = cmdQuery.trim().toLowerCase();
    return commands.filter((c) => {
      if (cmdStatusFilter && c.status !== cmdStatusFilter) return false;
      if (cmdKindFilter && c.kind !== cmdKindFilter) return false;
      if (q) {
        const hay = `${c.kind} ${c.status} ${c.exit_code ?? ''} ${c.id}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  });

  function toggleExpand(id: string) { expanded = { ...expanded, [id]: !expanded[id] }; }
  function hasDetail(c: CommandHistory) { return Boolean(c.stdout || c.stderr || c.error_message); }

  function requestCommand(kind: CommandKind, label: string, destructive: boolean) {
    pendingKind = kind;
    pendingLabel = label;
    destructiveCmd = destructive;
    confirmOpen = true;
  }

  async function executeCommand() {
    if (!pendingKind) return;
    try {
      const r = await helm.issueCommand(deviceId, pendingKind);
      toast.success(`${pendingLabel} queued`, `command ${r.command_id.slice(0, 8)} dispatched`);
      pendingKind = null;
      setTimeout(refresh, 500);
    } catch (e) {
      toast.error('Command failed', (e as Error).message);
    }
  }

  function fmtTime(iso: string | null): string {
    if (!iso) return '—';
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return '—';
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}Z`;
  }
  function fmtRelative(iso: string | null): string {
    if (!iso) return '—';
    const ms = Date.now() - Date.parse(iso);
    if (Number.isNaN(ms) || ms < 0) return '—';
    const s = Math.floor(ms / 1000);
    if (s < 60) return `${s}s ago`;
    const m = Math.floor(s / 60);
    if (m < 60) return `${m}m ago`;
    const h = Math.floor(m / 60);
    if (h < 24) return `${h}h ago`;
    return `${Math.floor(h / 24)}d ago`;
  }
  function uptime(d: Device | null): string {
    if (!d?.last_seen_at) return '—';
    return fmtRelative(d.last_seen_at).replace(' ago', '');
  }

  function commandTone(status: CommandHistory['status']): 'success' | 'danger' | 'info' | 'neutral' {
    if (status === 'succeeded') return 'success';
    if (status === 'failed' || status === 'timeout') return 'danger';
    if (status === 'running' || status === 'dispatched') return 'info';
    return 'neutral';
  }
</script>

{#if loading}
  <Divider stamp="[02]" label="DEVICE · LOADING…" />
  <div class="head-skel">
    <Skeleton width="220px" height="22px" variant="block" />
    <div class="head-meta"><Skeleton width="80px" /><Skeleton width="60px" /><Skeleton width="100px" /></div>
  </div>
  <div class="stats-skel">
    {#each Array(4) as _, i (i)}
      <div class="stat-skel"><Skeleton width="60%" /><Skeleton width="100px" height="20px" variant="block" /></div>
    {/each}
  </div>
  <div class="grid-skel">
    {#each Array(3) as _, i (i)}
      <div class="bigm-skel"><Skeleton width="100%" height="80px" variant="block" /></div>
    {/each}
  </div>
{:else if error}
  <div class="error-banner">
    <span class="stamp" style="color: var(--crit);">[ERR]</span>
    <span>{error}</span>
  </div>
{:else if device}
  {@const status = cartoStatus(device.status)}

  <!-- ── Header band ──────────────────────────────────────────── -->
  <div class="head">
    <div class="head-row1">
      <span class="stamp">[02] DEVICE · {device.id.slice(0, 8)}</span>
      <span class="stamp" style="color: var(--fg-4);">·</span>
      <span class="stamp" style="color: var(--fg-2);">{fmtRelative(device.last_seen_at)} since last seen</span>
    </div>
    <div class="head-row2">
      <h2 class="device-name mono">{device.hostname}</h2>
      <div class="head-badges">
        <Badge tone={statusBadgeTone(status)} mono dot>{statusLabel(status)}</Badge>
        {#if device.agent_version}<Badge tone="neutral" mono>agent {device.agent_version}</Badge>{/if}
        {#each Object.entries(device.tags) as [k, v]}
          <Badge tone="info" mono>{k}:{v}</Badge>
        {/each}
      </div>
    </div>
    <div class="stats">
      <Stat label="ID"        value={device.id} />
      <Stat label="HOSTNAME"  value={device.hostname} />
      <Stat label="UPTIME"    value={status === 'crit' ? '—' : uptime(device)} />
      <Stat label="LAST SEEN" value={fmtRelative(device.last_seen_at)} last />
    </div>
  </div>

  <!-- ── Tabs ─────────────────────────────────────────────────── -->
  <div class="tabs">
    <button type="button" class="tab" data-active={tab === 'overview'} onclick={() => (tab = 'overview')}>OVERVIEW</button>
    <button type="button" class="tab" data-active={tab === 'commands'} onclick={() => (tab = 'commands')}>COMMANDS&nbsp;<span class="tab-n">{commands.length}</span></button>
    <button type="button" class="tab" data-active={tab === 'info'}     onclick={() => (tab = 'info')}>INFO</button>
  </div>

  <!-- ── OVERVIEW ─────────────────────────────────────────────── -->
  {#if tab === 'overview'}
    <Divider stamp="[02.A]" label={`TELEMETRY · LAST ${windowMinutes >= 60 ? `${windowMinutes / 60}H` : `${windowMinutes}M`}`} />
    <div class="bigm-row">
      <BigMetric label="CPU"  value={liveCpu}  unit="%"  tone={tone(liveCpu, 'cpu')}  hist={denseSeries(series?.cpu_pct)} />
      <BigMetric label="MEM"  value={liveMem}  unit="%"  tone={tone(liveMem, 'mem')}  hist={denseSeries(series?.mem_pct)} />
      <BigMetric label="DISK" value={lastDisk} unit="%"  tone={tone(lastDisk, 'disk')} hist={denseSeries(series?.disk_pct)} />
      <BigMetric label="TEMP" value={lastTemp} unit="°C" tone={tone(lastTemp, 'temp')} hist={denseSeries(series?.temp_cpu_c)} />
    </div>

    <div class="window-row">
      <span class="lbl" style="color: var(--fg-3);">WINDOW</span>
      <div class="seg">
        {#each [
          { v: 5,    l: '5M' },
          { v: 60,   l: '1H' },
          { v: 360,  l: '6H' },
          { v: 1440, l: '24H' }
        ] as o (o.v)}
          <button type="button" class="seg-opt" data-active={windowMinutes === o.v} onclick={() => (windowMinutes = o.v)}>{o.l}</button>
        {/each}
      </div>
    </div>
  {/if}

  <!-- ── COMMANDS ─────────────────────────────────────────────── -->
  {#if tab === 'commands'}
    <Divider stamp="[02.A]" label="QUICK ACTIONS" />
    <div class="actions-grid">
      {#each COMMANDS as c (c.kind)}
        <button
          type="button"
          class="action"
          data-dest={c.destructive}
          onclick={() => requestCommand(c.kind, c.label, c.destructive)}
        >
          <Icon icon={c.icon} size="md" />
          <div class="action-label">{c.label}</div>
          <div class="action-desc">{c.desc}</div>
        </button>
      {/each}
    </div>

    <Divider stamp="[02.B]" label="HISTORY" />
    {#if commands.length === 0}
      <div class="empty">
        <span class="lbl">NO COMMANDS YET</span>
        <span class="num sub">use the quick actions above</span>
      </div>
    {:else}
      <div class="cmd-filters">
        <div class="search">
          <Icon icon={Search} size="sm" />
          <input
            type="text"
            bind:value={cmdQuery}
            placeholder="filter kind / status / id"
            autocomplete="off"
            spellcheck="false"
          />
        </div>
        <div class="seg">
          {#each ['', 'pending', 'dispatched', 'running', 'succeeded', 'failed', 'timeout'] as s (s)}
            <button type="button" class="seg-opt" data-active={cmdStatusFilter === s} onclick={() => (cmdStatusFilter = s)}>
              {s === '' ? 'ALL' : s.toUpperCase()}
            </button>
          {/each}
        </div>
        <span class="grow"></span>
        <span class="num filter-count">{filteredCommands.length} of {commands.length}</span>
      </div>

      <div class="cmd-table">
        <div class="cmd-head">
          <span class="th-expand"></span>
          <span class="th">Kind</span>
          <span class="th">Status</span>
          <span class="th th-r">Exit</span>
          <span class="th">Issued</span>
          <span class="th">Completed</span>
        </div>
        {#each filteredCommands as c, i (c.id)}
          {@const open = !!expanded[c.id]}
          {@const detail = hasDetail(c)}
          {@const isLast = i === filteredCommands.length - 1}
          <div class="cmd-row" data-last={isLast}>
            <button
              class="cmd-line"
              data-expandable={detail}
              onclick={() => detail && toggleExpand(c.id)}
              type="button"
            >
              <span class="th-expand">
                {#if detail}
                  <span class="expand-icon" data-open={open}><Icon icon={ChevronRight} size="xs" /></span>
                {/if}
              </span>
              <span class="td-kind mono">{c.kind}</span>
              <span class="td-status"><Badge tone={commandTone(c.status)} mono>{c.status}</Badge></span>
              <span class="td-exit mono">{c.exit_code ?? '—'}</span>
              <span class="td-time num">{fmtTime(c.created_at)}</span>
              <span class="td-time num">{c.completed_at ? fmtTime(c.completed_at) : '—'}</span>
            </button>
            {#if open && detail}
              <div class="cmd-detail">
                {#if c.error_message}
                  <div class="stream">
                    <div class="stream-label crit">error</div>
                    <pre class="stream-body mono">{c.error_message}</pre>
                  </div>
                {/if}
                {#if c.stdout}
                  <div class="stream">
                    <div class="stream-label">stdout</div>
                    <pre class="stream-body mono">{c.stdout}</pre>
                  </div>
                {/if}
                {#if c.stderr}
                  <div class="stream">
                    <div class="stream-label crit">stderr</div>
                    <pre class="stream-body mono">{c.stderr}</pre>
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  {/if}

  <!-- ── INFO ─────────────────────────────────────────────────── -->
  {#if tab === 'info'}
    <Divider stamp="[02.A]" label="IDENTITY" />
    <InfoGrid items={[
      ['DEVICE ID',   device.id],
      ['HOSTNAME',    device.hostname],
      ['STATUS',      device.status],
      ['AGENT',       device.agent_version ?? '—'],
      ['LAST SEEN',   device.last_seen_at ? new Date(device.last_seen_at).toISOString() : 'never'],
      ['TENANT',      'inherited from JWT']
    ]} />

    <div class="info-gap"></div>

    <Divider stamp="[02.B]" label="TAGS" />
    <div class="tags-frame">
      {#if Object.keys(device.tags).length === 0}
        <span class="num" style="color: var(--fg-3); padding: var(--s-5) var(--s-6); display: block;">no tags</span>
      {:else}
        <div class="tags">
          {#each Object.entries(device.tags) as [k, v] (k)}
            <Badge tone="info" mono>{k}:{v}</Badge>
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  <ConfirmDialog
    bind:open={confirmOpen}
    title={`${pendingLabel}?`}
    body={`Run ${pendingLabel} on ${device.hostname}.`}
    confirmLabel={pendingLabel}
    destructive={destructiveCmd}
    typeToConfirm={destructiveCmd ? device.hostname : undefined}
    onconfirm={executeCommand}
  />
{/if}

<!-- ── Inline sub-components (only used here) ────────────────── -->
{#snippet Stat({ label, value, last }: { label: string; value: string; last?: boolean })}
  <div class="stat" data-last={!!last}>
    <span class="lbl">{label}</span>
    <span class="stat-value mono">{value}</span>
  </div>
{/snippet}

{#snippet BigMetric({ label, value, unit, tone, hist }: {
  label: string;
  value: number | null;
  unit: string;
  tone: 'ok' | 'warn' | 'crit';
  hist: number[];
})}
  {@const color = tone === 'ok' ? 'var(--ok)' : tone === 'warn' ? 'var(--warn)' : 'var(--crit)'}
  <div class="bigm">
    <div class="bigm-head">
      <span class="lbl">{label}</span>
      <span class="bigm-value mono" style:color={value == null ? 'var(--fg-3)' : color}>
        {value == null ? '—' : Math.round(value)}{#if value != null}<span class="bigm-unit">{unit}</span>{/if}
      </span>
    </div>
    <div class="bigm-spark">
      {#if hist.length > 1}
        <Sparkline data={hist} {tone} height={40} />
      {:else}
        <MetricBar value={value == null ? null : Math.round(value)} {tone} ticked={false} />
      {/if}
    </div>
    <div class="bigm-foot num">
      <span>−{windowMinutes >= 60 ? `${windowMinutes / 60}h` : `${windowMinutes}m`}</span>
      <span>now</span>
    </div>
  </div>
{/snippet}

{#snippet InfoGrid({ items }: { items: [string, string][] })}
  <div class="info-grid">
    {#each items as [k, v], i (k)}
      <div class="info-row" data-r={i % 2 === 0 ? 'l' : 'r'} data-last={i >= items.length - 2}>
        <span class="lbl">{k}</span>
        <span class="info-v mono">{v}</span>
      </div>
    {/each}
  </div>
{/snippet}

<style>
  /* ── Header band ───────────────────────────────────────────── */
  .head { margin-bottom: var(--s-7); }
  .head-row1 {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin-bottom: var(--s-3);
  }
  .head-row2 {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-6);
    margin-bottom: var(--s-5);
  }
  .device-name {
    margin: 0;
    font-family: var(--f-mono);
    font-size: var(--t-xl);
    font-weight: var(--weight-medium);
    color: var(--fg);
    letter-spacing: -0.01em;
  }
  .head-badges {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border: 1px solid var(--line);
  }
  .stat {
    padding: var(--s-4) var(--s-6);
    border-right: 1px solid var(--line);
  }
  .stat[data-last='true'] { border-right: none; }
  .stat-value {
    display: block;
    margin-top: var(--s-2);
    font-size: var(--t-base);
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* ── Tabs ──────────────────────────────────────────────────── */
  .tabs {
    display: flex;
    gap: 0;
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s-6);
  }
  .tab {
    padding: var(--s-4) var(--s-6);
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    cursor: pointer;
    font-family: var(--f-mono);
    font-size: 11px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-2);
    margin-bottom: -1px;
    transition:
      color var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .tab:hover { color: var(--fg); }
  .tab[data-active='true'] {
    color: var(--fg);
    border-bottom-color: var(--accent);
  }
  .tab-n {
    font-size: 10px;
    color: var(--fg-3);
    margin-left: 4px;
  }
  .tab[data-active='true'] .tab-n { color: var(--accent); }

  /* ── BigMetric row + spark ────────────────────────────────── */
  .bigm-row {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }
  .bigm {
    padding: var(--s-5) var(--s-6);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .bigm:last-child { border-right: none; }
  .bigm-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .bigm-value {
    font-size: var(--t-2xl);
    font-feature-settings: 'tnum';
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }
  .bigm-unit {
    font-size: 12px;
    color: var(--fg-3);
    margin-left: 2px;
  }
  .bigm-spark { height: 40px; }
  .bigm-foot {
    display: flex;
    justify-content: space-between;
    font-size: 9px;
    color: var(--fg-4);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
  }

  /* ── Window selector ───────────────────────────────────────── */
  .window-row {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin-bottom: var(--s-7);
  }

  /* ── Action tiles (commands tab) ──────────────────────────── */
  .actions-grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }
  .action {
    padding: var(--s-6) var(--s-6);
    background: transparent;
    border: none;
    border-right: 1px solid var(--line);
    cursor: pointer;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 8px;
    color: var(--fg);
    transition: background var(--d-fast) var(--ease-out), color var(--d-fast) var(--ease-out);
  }
  .action:last-child { border-right: none; }
  .action:hover { background: var(--bg-1); color: var(--accent); }
  .action[data-dest='true']:hover { color: var(--crit); }
  .action-label {
    font-family: var(--f-sans);
    font-size: var(--t-base);
    font-weight: var(--weight-medium);
  }
  .action-desc {
    font-size: 11px;
    color: var(--fg-3);
  }

  /* ── Command history table ────────────────────────────────── */
  .cmd-filters {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin: var(--s-5) 0;
    flex-wrap: wrap;
  }
  .grow { flex: 1; }
  .filter-count { font-size: 11px; color: var(--fg-3); }

  .search {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 var(--s-5);
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    color: var(--fg-3);
    background: transparent;
    width: 280px;
    transition: border-color var(--d-fast) var(--ease-out);
  }
  .search:focus-within { border-color: var(--accent); }
  .search input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--fg);
    font-family: var(--f-mono);
    font-size: 12px;
    min-width: 0;
  }

  .seg {
    display: inline-flex;
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    padding: 1px;
  }
  .seg-opt {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    height: 26px;
    padding: 0 var(--s-5);
    font-family: var(--f-mono);
    font-size: 11px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    color: var(--fg-2);
    border-radius: var(--r-1);
    transition: background var(--d-fast) var(--ease-out), color var(--d-fast) var(--ease-out);
  }
  .seg-opt[data-active='true'] { background: var(--bg-3); color: var(--fg); }

  .cmd-table { border: 1px solid var(--line); }
  .cmd-head {
    display: grid;
    grid-template-columns: 28px 1fr 1fr 60px 1fr 1fr;
    gap: var(--s-5);
    padding: var(--s-4) var(--s-6);
    background: var(--bg-1);
    border-bottom: 1px solid var(--line);
  }
  .th { font-family: var(--f-mono); font-size: 10px; color: var(--fg-3); text-transform: uppercase; letter-spacing: var(--tr-wider); }
  .th-r { text-align: right; }
  .th-expand { width: 28px; }

  .cmd-row { border-bottom: 1px solid var(--line); }
  .cmd-row[data-last='true'] { border-bottom: none; }
  .cmd-line {
    display: grid;
    grid-template-columns: 28px 1fr 1fr 60px 1fr 1fr;
    gap: var(--s-5);
    padding: var(--s-4) var(--s-6);
    background: transparent;
    border: none;
    cursor: default;
    text-align: left;
    align-items: center;
    width: 100%;
    color: inherit;
  }
  .cmd-line[data-expandable='true'] { cursor: pointer; }
  .cmd-line[data-expandable='true']:hover { background: var(--bg-1); }

  .expand-icon {
    color: var(--fg-3);
    display: inline-flex;
    transition: transform var(--d-fast) var(--ease-out);
  }
  .expand-icon[data-open='true'] {
    transform: rotate(90deg);
    color: var(--accent);
  }

  .td-kind { font-size: var(--t-sm); color: var(--fg); }
  .td-status { font-size: var(--t-sm); }
  .td-exit { font-size: var(--t-sm); color: var(--fg); text-align: right; }
  .td-time { font-size: 11px; color: var(--fg-2); }

  .cmd-detail {
    background: var(--bg-2);
    padding: var(--s-5) var(--s-6) var(--s-6);
    border-top: 1px solid var(--line);
  }
  .stream + .stream { margin-top: var(--s-5); }
  .stream-label {
    font-family: var(--f-mono);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-3);
    margin-bottom: var(--s-2);
  }
  .stream-label.crit { color: var(--crit); }
  .stream-body {
    margin: 0;
    padding: var(--s-4) var(--s-5);
    background: var(--bg);
    border: 1px solid var(--line);
    font-size: 11px;
    line-height: 1.55;
    max-height: 320px;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--fg-1);
  }

  /* ── Info grid ─────────────────────────────────────────────── */
  .info-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    border: 1px solid var(--line);
    margin-top: var(--s-5);
  }
  .info-row {
    display: grid;
    grid-template-columns: 140px 1fr;
    padding: var(--s-4) var(--s-6);
    gap: var(--s-5);
    align-items: center;
    border-bottom: 1px solid var(--line);
  }
  .info-row[data-r='l'] { border-right: 1px solid var(--line); }
  .info-row[data-last='true'] { border-bottom: none; }
  .info-v { font-size: 12px; color: var(--fg); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .info-gap { height: var(--s-7); }

  .tags-frame {
    border: 1px solid var(--line);
    margin-top: var(--s-5);
  }
  .tags {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    padding: var(--s-5) var(--s-6);
  }

  /* ── Empty / error / skeleton ──────────────────────────────── */
  .empty {
    padding: var(--s-9);
    border: 1px dashed var(--line-2);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: var(--fg-3);
    margin-top: var(--s-5);
  }
  .empty .sub { font-size: 12px; color: var(--fg-2); }

  .error-banner {
    padding: var(--s-6);
    border: 1px solid var(--crit);
    color: var(--fg);
    display: flex;
    align-items: center;
    gap: var(--s-5);
  }

  .head-skel { display: flex; flex-direction: column; gap: var(--s-3); margin: var(--s-5) 0 var(--s-7); }
  .head-meta { display: flex; gap: var(--s-3); }
  .stats-skel {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border: 1px solid var(--line);
    margin-bottom: var(--s-7);
  }
  .stat-skel {
    padding: var(--s-5) var(--s-6);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .stat-skel:last-child { border-right: none; }
  .grid-skel {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1px;
    background: var(--line);
    border: 1px solid var(--line);
  }
  .bigm-skel {
    background: var(--bg);
    padding: var(--s-5) var(--s-6);
  }
</style>
