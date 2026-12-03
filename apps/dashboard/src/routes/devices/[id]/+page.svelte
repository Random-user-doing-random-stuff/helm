<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import {
    helm,
    type Device,
    type MetricsSeries,
    type CommandHistory,
    type CommandKind,
    type AgentRelease,
  } from '#lib/api/client';
  import { live } from '#lib/stores/live.svelte';
  import { toast } from '#lib/stores/toast.svelte';
  import Divider from '#lib/components/Divider.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Skeleton from '#lib/components/Skeleton.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
  import StatCell from '#lib/components/StatCell.svelte';
  import BigMetric from '#lib/components/BigMetric.svelte';
  import InfoGrid from '#lib/components/InfoGrid.svelte';
  import Segmented from '#lib/components/Segmented.svelte';
  import SearchInput from '#lib/components/SearchInput.svelte';
  import Select from '#lib/components/Select.svelte';
  import { ChevronRight, RefreshCw, HardDrive, Trash2, Power, PowerOff } from '@lucide/svelte';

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
  let pendingPayload = $state<Record<string, unknown>>({});

  // Agent self-update: published releases + the picked one (option value is
  // the array index, so version/arch never need parsing back out).
  let releases = $state<AgentRelease[]>([]);
  let selectedReleaseIdx = $state('');

  // Command table state.
  let cmdStatusFilter = $state('');
  let cmdKindFilter = $state('');
  let cmdQuery = $state('');
  let expanded = $state<Record<string, boolean>>({});

  // The [id] route guarantees the param; assert it so it's `string`, not
  // `string | undefined` (noUncheckedIndexedAccess), for the calls below.
  const deviceId = $derived($page.params.id!);
  // Collapse the verbose Rust target triple to something readable in the picker.
  function friendlyArch(triple: string): string {
    if (triple.includes('aarch64')) return 'ARM64';
    if (triple.includes('armv7') || triple.startsWith('arm-')) return 'ARMv7';
    if (triple.includes('x86_64')) return 'x86-64';
    if (triple.includes('i686') || triple.includes('i586')) return 'x86';
    return triple;
  }
  const releaseOptions = $derived(
    releases.map((r, i) => ({ value: String(i), label: `${r.version} · ${friendlyArch(r.arch)}` })),
  );

  async function refresh() {
    try {
      const [d, m, cs, rel] = await Promise.all([
        helm.getDevice(deviceId),
        helm.getMetrics(deviceId, windowMinutes),
        helm.listCommands(deviceId),
        helm.listAgentReleases().catch(() => [] as AgentRelease[]),
      ]);
      device = d;
      series = m;
      commands = cs;
      releases = rel;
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
    helm
      .getMetrics(deviceId, win)
      .then((s) => (series = s))
      .catch(() => {});
  });

  // ─────────────────────────────────────────────────────────────────
  // Live metrics + tones
  // ─────────────────────────────────────────────────────────────────
  const liveCpu = $derived(live.metrics[deviceId]?.cpu ?? null);
  const liveMem = $derived(live.metrics[deviceId]?.mem ?? null);

  // Effective last-seen: a live metric event is fresher than the REST snapshot,
  // so a streaming device reads "just now" instead of a stale timestamp. Updates
  // every metric (~2s) while online; freezes when the device goes quiet (and the
  // status badge flips to Offline via the server's StatusChanged).
  const lastSeenIso = $derived.by(() => {
    const liveTs = live.metrics[deviceId]?.ts ?? 0;
    const restTs = device?.last_seen_at ? Date.parse(device.last_seen_at) : 0;
    const ms = Math.max(liveTs, restTs);
    return ms > 0 ? new Date(ms).toISOString() : null;
  });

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

  function tone(
    v: number | null | undefined,
    kind: 'cpu' | 'mem' | 'disk' | 'temp' = 'cpu',
  ): 'ok' | 'warn' | 'crit' {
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

  function statusLabel(s: 'ok' | 'warn' | 'crit' | 'unk'): string {
    return s === 'ok' ? 'Online' : s === 'warn' ? 'Degraded' : s === 'crit' ? 'Offline' : 'Unknown';
  }

  function statusBadgeTone(
    s: 'ok' | 'warn' | 'crit' | 'unk',
  ): 'success' | 'warn' | 'danger' | 'neutral' {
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
  const COMMANDS: {
    kind: CommandKind;
    label: string;
    destructive: boolean;
    icon: typeof RefreshCw;
    desc: string;
  }[] = [
    {
      kind: 'clear_tmp',
      label: 'Clear /tmp',
      destructive: false,
      icon: Trash2,
      desc: 'Free workspace',
    },
    {
      kind: 'collect_diagnostics',
      label: 'Collect diagnostics',
      destructive: false,
      icon: HardDrive,
      desc: 'Tarball logs',
    },
    {
      kind: 'restart_service',
      label: 'Restart service',
      destructive: false,
      icon: RefreshCw,
      desc: 'Re-push config',
    },
    { kind: 'reboot', label: 'Reboot', destructive: true, icon: Power, desc: 'Drops SSH sessions' },
    {
      kind: 'shutdown',
      label: 'Shutdown',
      destructive: true,
      icon: PowerOff,
      desc: 'Manual restart needed',
    },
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

  function toggleExpand(id: string) {
    expanded = { ...expanded, [id]: !expanded[id] };
  }
  function hasDetail(c: CommandHistory) {
    return Boolean(c.stdout || c.stderr || c.error_message);
  }

  function requestCommand(kind: CommandKind, label: string, destructive: boolean) {
    pendingKind = kind;
    pendingLabel = label;
    destructiveCmd = destructive;
    pendingPayload = {};
    confirmOpen = true;
  }

  function requestUpdate() {
    const rel = releases[Number(selectedReleaseIdx)];
    if (!rel) {
      toast.error('Pick a version', 'choose a published build to roll out');
      return;
    }
    pendingKind = 'update_agent';
    pendingLabel = `Update to ${rel.version}`;
    destructiveCmd = true; // the agent swaps its binary and restarts
    pendingPayload = { version: rel.version, arch: rel.arch };
    confirmOpen = true;
  }

  async function executeCommand() {
    if (!pendingKind) return;
    try {
      const r = await helm.issueCommand(deviceId, pendingKind, pendingPayload);
      toast.success(`${pendingLabel} queued`, `command ${r.command_id.slice(0, 8)} dispatched`);
      pendingKind = null;
      pendingPayload = {};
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

  function commandTone(
    status: CommandHistory['status'],
  ): 'success' | 'danger' | 'info' | 'neutral' {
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
    <div class="head-meta">
      <Skeleton width="80px" /><Skeleton width="60px" /><Skeleton width="100px" />
    </div>
  </div>
  <div class="stats-skel">
    {#each Array(4) as _, i (i)}
      <div class="stat-skel">
        <Skeleton width="60%" /><Skeleton width="100px" height="20px" variant="block" />
      </div>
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
      <span class="stamp" style="color: var(--fg-2);"
        >{fmtRelative(lastSeenIso)} since last seen</span
      >
    </div>
    <div class="head-row2">
      <h2 class="device-name mono">{device.hostname}</h2>
      <div class="head-badges">
        <Badge tone={statusBadgeTone(status)} mono dot>{statusLabel(status)}</Badge>
        {#if device.agent_version}<Badge tone="neutral" mono>agent {device.agent_version}</Badge
          >{/if}
        {#each Object.entries(device.tags) as [k, v] (k)}
          <Badge tone="info" mono>{k}:{v}</Badge>
        {/each}
      </div>
    </div>
    <div class="stats">
      <StatCell label="ID" value={device.id} />
      <StatCell label="HOSTNAME" value={device.hostname} />
      <StatCell label="UPTIME" value={status === 'crit' ? '—' : uptime(device)} />
      <StatCell label="LAST SEEN" value={fmtRelative(lastSeenIso)} last />
    </div>
  </div>

  <!-- ── Tabs ─────────────────────────────────────────────────── -->
  <div class="tabs">
    <button
      type="button"
      class="tab"
      data-active={tab === 'overview'}
      onclick={() => (tab = 'overview')}>OVERVIEW</button
    >
    <button
      type="button"
      class="tab"
      data-active={tab === 'commands'}
      onclick={() => (tab = 'commands')}
      >COMMANDS&nbsp;<span class="tab-n">{commands.length}</span></button
    >
    <button type="button" class="tab" data-active={tab === 'info'} onclick={() => (tab = 'info')}
      >INFO</button
    >
  </div>

  <!-- ── OVERVIEW ─────────────────────────────────────────────── -->
  {#if tab === 'overview'}
    <Divider
      stamp="[02.A]"
      label={`TELEMETRY · LAST ${windowMinutes >= 60 ? `${windowMinutes / 60}H` : `${windowMinutes}M`}`}
    />
    {@const winLabel = windowMinutes >= 60 ? `${windowMinutes / 60}h` : `${windowMinutes}m`}
    <div class="bigm-row">
      <BigMetric
        label="CPU"
        value={liveCpu}
        unit="%"
        tone={tone(liveCpu, 'cpu')}
        hist={denseSeries(series?.cpu_pct)}
        windowLabel={winLabel}
      />
      <BigMetric
        label="MEM"
        value={liveMem}
        unit="%"
        tone={tone(liveMem, 'mem')}
        hist={denseSeries(series?.mem_pct)}
        windowLabel={winLabel}
      />
      <BigMetric
        label="DISK"
        value={lastDisk}
        unit="%"
        tone={tone(lastDisk, 'disk')}
        hist={denseSeries(series?.disk_pct)}
        windowLabel={winLabel}
      />
      <BigMetric
        label="TEMP"
        value={lastTemp}
        unit="°C"
        tone={tone(lastTemp, 'temp')}
        hist={denseSeries(series?.temp_cpu_c)}
        windowLabel={winLabel}
      />
    </div>

    <div class="window-row">
      <span class="lbl" style="color: var(--fg-3);">WINDOW</span>
      <Segmented
        ariaLabel="Telemetry window"
        value={String(windowMinutes)}
        options={[
          { value: '5', label: '5M' },
          { value: '60', label: '1H' },
          { value: '360', label: '6H' },
          { value: '1440', label: '24H' },
        ]}
        onchange={(v) => (windowMinutes = parseInt(v, 10))}
      />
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

    <Divider stamp="[02.U]" label="UPDATE AGENT" />
    <div class="update-agent">
      {#if releases.length === 0}
        <div class="empty">
          <span class="lbl">NO RELEASES PUBLISHED</span>
          <span class="num sub">publish one with <code>helmctl agent-release push</code></span>
        </div>
      {:else}
        <div class="update-row">
          <Select
            bind:value={selectedReleaseIdx}
            options={releaseOptions}
            placeholder="select a version…"
          />
          <button
            type="button"
            class="update-btn"
            disabled={!selectedReleaseIdx}
            onclick={requestUpdate}
          >
            <Icon icon={RefreshCw} size="sm" />
            <span>Update agent</span>
          </button>
        </div>
        <div class="update-hint num sub">
          current: {device?.agent_version ?? '—'} · the agent verifies + swaps, then reconnects
        </div>
      {/if}
    </div>

    <Divider stamp="[02.B]" label="HISTORY" />
    {#if commands.length === 0}
      <div class="empty">
        <span class="lbl">NO COMMANDS YET</span>
        <span class="num sub">use the quick actions above</span>
      </div>
    {:else}
      <div class="cmd-filters">
        <SearchInput bind:value={cmdQuery} placeholder="filter kind / status / id" width="280px" />
        <Segmented
          bind:value={cmdStatusFilter}
          ariaLabel="Command status filter"
          options={[
            { value: '', label: 'ALL' },
            { value: 'pending', label: 'PENDING' },
            { value: 'dispatched', label: 'DISPATCHED' },
            { value: 'running', label: 'RUNNING' },
            { value: 'succeeded', label: 'SUCCEEDED' },
            { value: 'failed', label: 'FAILED' },
            { value: 'timeout', label: 'TIMEOUT' },
          ]}
        />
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
                  <span class="expand-icon" data-open={open}
                    ><Icon icon={ChevronRight} size="xs" /></span
                  >
                {/if}
              </span>
              <span class="td-kind mono">{c.kind}</span>
              <span class="td-status"
                ><Badge tone={commandTone(c.status)} mono>{c.status}</Badge></span
              >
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
    <InfoGrid
      items={[
        ['DEVICE ID', device.id],
        ['HOSTNAME', device.hostname],
        ['STATUS', device.status],
        ['AGENT', device.agent_version ?? '—'],
        ['LAST SEEN', device.last_seen_at ? new Date(device.last_seen_at).toISOString() : 'never'],
        ['TENANT', 'inherited from JWT'],
      ]}
    />

    <div class="info-gap"></div>

    <Divider stamp="[02.B]" label="TAGS" />
    <div class="tags-frame">
      {#if Object.keys(device.tags).length === 0}
        <span
          class="num"
          style="color: var(--fg-3); padding: var(--s-5) var(--s-6); display: block;">no tags</span
        >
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

<style>
  /* ── Header band ───────────────────────────────────────────── */
  .head {
    margin-bottom: var(--s-7);
  }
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
  /* .stat / .stat-value lived here when this page owned its own inline
     "Stat" snippet; the styles moved into <StatCell> in the DS. Kept the
     comment so the gap below the .stats grid is intentional. */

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
  .tab:hover {
    color: var(--fg);
  }
  .tab[data-active='true'] {
    color: var(--fg);
    border-bottom-color: var(--accent);
  }
  .tab-n {
    font-size: 10px;
    color: var(--fg-3);
    margin-left: 4px;
  }
  .tab[data-active='true'] .tab-n {
    color: var(--accent);
  }

  /* BigMetric internals live in <BigMetric> now. This page only owns
     the grid container that holds the four cells side-by-side. */
  .bigm-row {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }
  @media (max-width: 768px) {
    .bigm-row {
      grid-template-columns: repeat(2, 1fr);
    }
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
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--s-3);
    margin: var(--s-5) 0 var(--s-7);
  }
  .action {
    padding: var(--s-4) var(--s-5);
    background: var(--bg-1);
    border: 1px solid var(--line);
    cursor: pointer;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--fg);
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .action :global(svg) {
    color: var(--fg-3);
    transition: color var(--d-fast) var(--ease-out);
  }
  .action:hover {
    border-color: var(--accent);
    color: var(--accent);
  }
  .action:hover :global(svg) {
    color: var(--accent);
  }
  .action[data-dest='true']:hover {
    border-color: var(--crit);
    color: var(--crit);
  }
  .action[data-dest='true']:hover :global(svg) {
    color: var(--crit);
  }
  .action-label {
    font-family: var(--f-sans);
    font-size: var(--t-sm);
    font-weight: var(--weight-medium);
  }
  .action-desc {
    font-size: 11px;
    color: var(--fg-3);
    line-height: 1.3;
  }

  /* Update-agent panel */
  .update-agent {
    margin: var(--s-5) 0 var(--s-7);
  }
  .update-row {
    display: flex;
    gap: var(--s-3);
    align-items: stretch;
    max-width: 520px;
  }
  .update-row :global(.wrap) {
    flex: 1 1 auto;
    min-width: 0;
  }
  .update-btn {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: var(--s-2);
    padding: 0 var(--s-5);
    background: var(--bg-1);
    border: 1px solid var(--line);
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: var(--t-sm);
    font-weight: var(--weight-medium);
    white-space: nowrap;
    cursor: pointer;
    transition:
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .update-btn:hover:not(:disabled) {
    border-color: var(--crit);
    color: var(--crit);
  }
  .update-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .update-hint {
    margin-top: var(--s-3);
  }

  /* ── Command history table ────────────────────────────────── */
  .cmd-filters {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin: var(--s-5) 0;
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
  }
  .filter-count {
    font-size: 11px;
    color: var(--fg-3);
  }

  /* .search + .seg are now <SearchInput> + <Segmented> DS components. */

  .cmd-table {
    border: 1px solid var(--line);
  }
  .cmd-head {
    display: grid;
    grid-template-columns: 28px 1fr 1fr 60px 1fr 1fr;
    gap: var(--s-5);
    /* Vertical padding follows the density token so compact↔regular changes the
       command-table row rhythm (regular --s-4 / compact --s-3). */
    padding: var(--row-padding-y) var(--s-6);
    background: var(--bg-1);
    border-bottom: 1px solid var(--line);
  }
  .th {
    font-family: var(--f-mono);
    font-size: 10px;
    color: var(--fg-3);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
  }
  .th-r {
    text-align: right;
  }
  .th-expand {
    width: 28px;
  }

  .cmd-row {
    border-bottom: 1px solid var(--line);
  }
  .cmd-row[data-last='true'] {
    border-bottom: none;
  }
  .cmd-line {
    display: grid;
    grid-template-columns: 28px 1fr 1fr 60px 1fr 1fr;
    gap: var(--s-5);
    padding: var(--row-padding-y) var(--s-6);
    background: transparent;
    border: none;
    cursor: default;
    text-align: left;
    align-items: center;
    width: 100%;
    color: inherit;
  }
  .cmd-line[data-expandable='true'] {
    cursor: pointer;
  }
  .cmd-line[data-expandable='true']:hover {
    background: var(--bg-1);
  }

  .expand-icon {
    color: var(--fg-3);
    display: inline-flex;
    transition: transform var(--d-fast) var(--ease-out);
  }
  .expand-icon[data-open='true'] {
    transform: rotate(90deg);
    color: var(--accent);
  }

  .td-kind {
    font-size: var(--t-sm);
    color: var(--fg);
  }
  .td-status {
    font-size: var(--t-sm);
  }
  .td-exit {
    font-size: var(--t-sm);
    color: var(--fg);
    text-align: right;
  }
  .td-time {
    font-size: 11px;
    color: var(--fg-2);
  }

  .cmd-detail {
    background: var(--bg-2);
    padding: var(--s-5) var(--s-6) var(--s-6);
    border-top: 1px solid var(--line);
  }
  .stream + .stream {
    margin-top: var(--s-5);
  }
  .stream-label {
    font-family: var(--f-mono);
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    color: var(--fg-3);
    margin-bottom: var(--s-2);
  }
  .stream-label.crit {
    color: var(--crit);
  }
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

  /* InfoGrid internals live in <InfoGrid>. */

  .info-gap {
    height: var(--s-7);
  }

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
  .empty .sub {
    font-size: 12px;
    color: var(--fg-2);
  }

  .error-banner {
    padding: var(--s-6);
    border: 1px solid var(--crit);
    color: var(--fg);
    display: flex;
    align-items: center;
    gap: var(--s-5);
  }

  .head-skel {
    display: flex;
    flex-direction: column;
    gap: var(--s-3);
    margin: var(--s-5) 0 var(--s-7);
  }
  .head-meta {
    display: flex;
    gap: var(--s-3);
  }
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
  .stat-skel:last-child {
    border-right: none;
  }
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
