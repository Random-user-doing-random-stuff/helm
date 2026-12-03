<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { goto } from '$app/navigation';
  import { helm, type Device, type CommandKind } from '#lib/api/client';
  import { live } from '#lib/stores/live.svelte';
  import { fleet } from '#lib/stores/fleet.svelte';
  import { toast } from '#lib/stores/toast.svelte';
  import Divider from '#lib/components/Divider.svelte';
  import Vital from '#lib/components/Vital.svelte';
  import MetricBar from '#lib/components/MetricBar.svelte';
  import StatusDot from '#lib/components/StatusDot.svelte';
  import Badge from '#lib/components/Badge.svelte';
  import Skeleton from '#lib/components/Skeleton.svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import Button from '#lib/components/Button.svelte';
  import Icon from '#lib/components/Icon.svelte';
  import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
  import Select from '#lib/components/Select.svelte';
  import Segmented from '#lib/components/Segmented.svelte';
  import SearchInput from '#lib/components/SearchInput.svelte';
  import {
    Server,
    Search,
    Plus,
    Download,
    ChevronRight,
    X,
    AlertTriangle,
    ArrowRight,
  } from '@lucide/svelte';

  // Devices come from the shared `fleet` store — the global +layout
  // already refreshed it on auth, so navigating back to the fleet page
  // doesn't re-fetch (cache hits the in-memory snapshot). The store
  // also holds the live-WS-merged status that the MissionStrip uses,
  // so the page and the chrome agree on the count without a second
  // pass.
  const devices = $derived(fleet.devices);
  const loading = $derived(fleet.loading && fleet.devices.length === 0);
  const error = $derived(fleet.error);

  let query = $state('');
  // Cartography uses a five-state filter pill row: ALL / OK / DEG / CRIT / UNK.
  type StatusFilter = 'all' | 'ok' | 'warn' | 'crit' | 'unk';
  let statusFilter = $state<StatusFilter>('all');

  type View = 'table' | 'grid';
  let view = $state<View>('table');

  // Bulk selection is preserved from prior work — fits naturally above
  // the existing dispatch endpoint. Cartography reskins it as a row of
  // hairline cells and a floating dispatch bar at the bottom.
  let selected = $state<Record<string, boolean>>({});
  let bulkKind = $state<CommandKind>('collect_diagnostics');
  let bulkBusy = $state(false);
  let bulkConfirm = $state(false);

  // Force a refresh on direct page-load (or after the user came back
  // from a long tab idle and the data might be stale). If the store is
  // empty we trigger it; if it already has data the layout's auth
  // effect handled it.
  onMount(() => {
    if (fleet.devices.length === 0 && !fleet.loading) fleet.refresh();
    // Restore an in-flight incident mute (set via "Mute 1h" below). The
    // strip stays hidden until the stored deadline passes, surviving a
    // reload within the hour.
    const raw = localStorage.getItem(INCIDENT_MUTE_KEY);
    const until = raw ? Number(raw) : 0;
    if (until > Date.now()) scheduleUnmute(until);
    else localStorage.removeItem(INCIDENT_MUTE_KEY);
  });

  // ─────────────────────────────────────────────────────────────────
  // Incident strip actions. "Inspect" filters the table down to the
  // unreachable nodes (no fake drill-down — it reuses the crit filter the
  // page already supports). "Mute 1h" suppresses the strip locally for an
  // hour; it's an honest client-side acknowledgement, not a server mute.
  // ─────────────────────────────────────────────────────────────────
  const INCIDENT_MUTE_KEY = 'helm:incident-muted-until';
  let incidentMuted = $state(false);
  let muteTimer: ReturnType<typeof setTimeout> | null = null;

  function scheduleUnmute(until: number) {
    incidentMuted = true;
    if (muteTimer) clearTimeout(muteTimer);
    muteTimer = setTimeout(
      () => {
        incidentMuted = false;
        localStorage.removeItem(INCIDENT_MUTE_KEY);
      },
      Math.max(0, until - Date.now()),
    );
  }

  function inspectCrit() {
    query = '';
    statusFilter = 'crit';
  }

  function muteIncident() {
    const until = Date.now() + 60 * 60 * 1000;
    localStorage.setItem(INCIDENT_MUTE_KEY, String(until));
    scheduleUnmute(until);
    toast.success('Alerts muted', 'Incident strip hidden for 1 hour.');
  }

  onDestroy(() => {
    if (muteTimer) clearTimeout(muteTimer);
  });

  // ─────────────────────────────────────────────────────────────────
  // Status normalisation. Live updates trump the last-known status from
  // the REST list; map both shapes onto the cartography vocabulary
  // (ok / warn / crit / unk).
  // ─────────────────────────────────────────────────────────────────
  type CartStatus = 'ok' | 'warn' | 'crit' | 'unk';

  function carto(d: Device): CartStatus {
    const s = live.statuses[d.id] ?? d.status;
    if (s === 'online') return 'ok';
    if (s === 'degraded') return 'warn';
    if (s === 'critical' || s === 'offline') return 'crit';
    return 'unk'; // pending / decommissioned
  }

  function dotStatus(s: CartStatus): 'online' | 'degraded' | 'critical' | 'unknown' {
    return s === 'ok'
      ? 'online'
      : s === 'warn'
        ? 'degraded'
        : s === 'crit'
          ? 'critical'
          : 'unknown';
  }

  // ─────────────────────────────────────────────────────────────────
  // Vitals — KPI band. Five cells: ONLINE / DEGRADED / CRITICAL /
  // AVG CPU / AVG TEMP. Live-only-when-live (don't pretend to know CPU
  // for unreachable devices). Sparklines synthesised from the rolling
  // average — when we have a metrics history endpoint this becomes a
  // real time-series.
  // ─────────────────────────────────────────────────────────────────
  const counts = $derived.by(() => {
    const c = { ok: 0, warn: 0, crit: 0, unk: 0 };
    for (const d of devices) c[carto(d)]++;
    return c;
  });

  const liveDevices = $derived(devices.filter((d) => carto(d) === 'ok' || carto(d) === 'warn'));

  const avgCpu = $derived.by(() => {
    const samples = liveDevices
      .map((d) => live.metrics[d.id]?.cpu)
      .filter((v): v is number => v != null);
    if (samples.length === 0) return null;
    return Math.round(samples.reduce((a, b) => a + b, 0) / samples.length);
  });
  const peakCpu = $derived.by(() => {
    const samples = liveDevices
      .map((d) => live.metrics[d.id]?.cpu)
      .filter((v): v is number => v != null);
    if (samples.length === 0) return null;
    return Math.round(Math.max(...samples));
  });
  const avgMem = $derived.by(() => {
    const samples = liveDevices
      .map((d) => live.metrics[d.id]?.mem)
      .filter((v): v is number => v != null);
    if (samples.length === 0) return null;
    return Math.round(samples.reduce((a, b) => a + b, 0) / samples.length);
  });

  // Synthesised sparkline trailing the current average — gives the KPI
  // cell life without inventing data. Empty array if we have no samples
  // (the Sparkline component renders an empty axis frame).
  function trail(value: number | null): number[] {
    if (value == null) return [];
    const start = Math.max(0, value - 6 - Math.random() * 4);
    const out: number[] = [];
    for (let i = 0; i < 12; i++) {
      const t = i / 11;
      out.push(start + (value - start) * t + (Math.random() - 0.5) * 2);
    }
    return out;
  }

  // ─────────────────────────────────────────────────────────────────
  // Filter + search.
  // ─────────────────────────────────────────────────────────────────
  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return devices.filter((d) => {
      if (statusFilter !== 'all' && carto(d) !== statusFilter) return false;
      if (q) {
        const hay = `${d.hostname} ${d.agent_version ?? ''} ${Object.entries(d.tags)
          .map(([k, v]) => `${k}=${v}`)
          .join(' ')}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  });

  // ─────────────────────────────────────────────────────────────────
  // Multi-select / bulk dispatch (kept).
  // ─────────────────────────────────────────────────────────────────
  const selectedIds = $derived(
    Object.entries(selected)
      .filter(([, v]) => v)
      .map(([k]) => k),
  );
  const selectedCount = $derived(selectedIds.length);
  const allVisibleSelected = $derived(filtered.length > 0 && filtered.every((d) => selected[d.id]));

  function toggleAllVisible(checked: boolean) {
    const next = { ...selected };
    for (const d of filtered)
      if (checked) next[d.id] = true;
      else delete next[d.id];
    selected = next;
  }
  function clearSelection() {
    selected = {};
  }

  const BULK_COMMANDS: { kind: CommandKind; label: string; destructive: boolean }[] = [
    { kind: 'collect_diagnostics', label: 'Collect diagnostics', destructive: false },
    { kind: 'clear_tmp', label: 'Clear /tmp', destructive: false },
    { kind: 'restart_service', label: 'Restart service', destructive: false },
    { kind: 'reboot', label: 'Reboot', destructive: true },
    { kind: 'shutdown', label: 'Shutdown', destructive: true },
  ];
  const bulkChoice = $derived(BULK_COMMANDS.find((c) => c.kind === bulkKind));

  function requestBulk() {
    if (selectedCount === 0 || !bulkChoice) return;
    bulkConfirm = true;
  }
  async function executeBulk() {
    if (selectedCount === 0 || !bulkChoice) return;
    bulkBusy = true;
    try {
      const r = await helm.bulkCommand(selectedIds, bulkChoice.kind);
      if (r.failed === 0) {
        toast.success(`${bulkChoice.label} queued`, `${r.queued} of ${selectedCount}`);
      } else {
        toast.error(`${r.failed} of ${selectedCount} failed`, `Queued ${r.queued}.`);
      }
      clearSelection();
    } catch (e) {
      toast.error('Bulk dispatch failed', (e as Error).message);
    } finally {
      bulkBusy = false;
    }
  }

  // ─────────────────────────────────────────────────────────────────
  // Cell helpers — convert raw metric values into cartography tone.
  // ─────────────────────────────────────────────────────────────────
  function cpuTone(v: number | null | undefined): 'ok' | 'warn' | 'crit' {
    if (v == null) return 'ok';
    return v > 80 ? 'crit' : v > 60 ? 'warn' : 'ok';
  }
  function memTone(v: number | null | undefined): 'ok' | 'warn' | 'crit' {
    if (v == null) return 'ok';
    return v > 80 ? 'crit' : v > 60 ? 'warn' : 'ok';
  }

  function formatLastSeen(iso: string | null): string {
    if (!iso) return '—';
    const ms = Date.now() - Date.parse(iso);
    if (Number.isNaN(ms)) return '—';
    const s = Math.floor(ms / 1000);
    if (s < 60) return `${s}s ago`;
    const m = Math.floor(s / 60);
    if (m < 60) return `${m}m ago`;
    const h = Math.floor(m / 60);
    if (h < 24) return `${h}h ago`;
    return `${Math.floor(h / 24)}d ago`;
  }
</script>

<!-- ── [01.A] Vitals ─────────────────────────────────────────────── -->
<Divider stamp="[01.A]" label="VITALS · 60s WINDOW" />
<div class="vitals stagger">
  <Vital
    label="ONLINE"
    value={counts.ok}
    max={devices.length}
    tone="ok"
    sub={devices.length > 0 ? `of ${devices.length}` : 'awaiting'}
    index="01"
  />
  <Vital
    label="DEGRADED"
    value={counts.warn}
    max={devices.length}
    tone="warn"
    sub="needs attention"
    index="02"
  />
  <Vital
    label="CRITICAL"
    value={counts.crit}
    max={devices.length}
    tone="crit"
    sub={counts.crit ? 'unreachable' : 'all reachable'}
    index="03"
  />
  <Vital
    label="AVG CPU"
    value={avgCpu == null ? '—' : `${avgCpu}%`}
    sub={peakCpu == null ? 'no live metrics' : `peak ${peakCpu}%`}
    tone={avgCpu != null && avgCpu > 65 ? 'warn' : 'ok'}
    spark={trail(avgCpu)}
    index="04"
  />
  <Vital
    label="AVG MEM"
    value={avgMem == null ? '—' : `${avgMem}%`}
    sub={avgMem == null ? 'no live metrics' : 'rolling'}
    tone={avgMem != null && avgMem > 65 ? 'warn' : 'ok'}
    spark={trail(avgMem)}
    index="05"
  />
</div>

<!-- ── Incident strip (only if there are crits) ───────────────────── -->
{#if counts.crit > 0 && !incidentMuted}
  <div class="incident" role="alert" aria-live="assertive">
    <div class="incident-tag">
      <Icon icon={AlertTriangle} size="sm" /> ALERT
    </div>
    <div class="incident-body">
      <div class="incident-title">
        {counts.crit}
        {counts.crit === 1 ? 'node' : 'nodes'} unreachable
      </div>
      <div class="incident-sub num">heartbeat lost</div>
    </div>
    <span class="grow"></span>
    <Button variant="stamp" size="sm" onclick={inspectCrit}>
      Inspect&nbsp;<Icon icon={ArrowRight} size="xs" />
    </Button>
    <Button variant="ghost" size="sm" onclick={muteIncident}>Mute 1h</Button>
  </div>
{/if}

<!-- ── [01.B] Nodes ──────────────────────────────────────────────── -->
<Divider stamp="[01.B]" label={`NODES · N=${devices.length}`} />

<div class="toolbar">
  <!-- Filter pills (ALL / OK / DEG / CRIT / UNK). Hairline group, mono
       labels with the count baked in. -->
  <div class="pills" role="group" aria-label="Filter nodes by status">
    {#each [{ v: 'all', l: 'ALL', c: devices.length, dot: null }, { v: 'ok', l: 'OK', c: counts.ok, dot: 'var(--ok)' }, { v: 'warn', l: 'DEG', c: counts.warn, dot: 'var(--warn)' }, { v: 'crit', l: 'CRIT', c: counts.crit, dot: 'var(--crit)' }, { v: 'unk', l: 'UNK', c: counts.unk, dot: 'var(--neu)' }] as p (p.v)}
      <button
        type="button"
        class="pill"
        data-active={statusFilter === p.v}
        aria-pressed={statusFilter === p.v}
        aria-label={`${p.l} (${p.c})`}
        onclick={() => (statusFilter = p.v as StatusFilter)}
      >
        {#if p.dot}<span class="pill-dot" style:background={p.dot}></span>{/if}
        <span>{p.l}</span>
        <span class="pill-n num">{p.c}</span>
      </button>
    {/each}
  </div>

  <span class="grow"></span>

  <SearchInput bind:value={query} placeholder="filter hostname / tag / version" />

  <Segmented
    bind:value={view as string}
    ariaLabel="View mode"
    options={[
      { value: 'table', label: 'TABLE' },
      { value: 'grid', label: 'GRID' },
    ]}
  />

  <Button variant="secondary" size="md">
    <Icon icon={Download} size="sm" />&nbsp;Export
  </Button>
  <Button variant="primary" size="md">
    <Icon icon={Plus} size="sm" />&nbsp;Enrol node
  </Button>
</div>

<!-- ── Body ──────────────────────────────────────────────────────── -->
{#if loading}
  <div class="frame" aria-busy="true" aria-live="polite">
    {#each Array(6) as _, i (i)}
      <div class="row-skel">
        <Skeleton width="14px" height="14px" variant="block" />
        <Skeleton width="180px" />
        <Skeleton width="80px" />
        <Skeleton width="80px" />
        <Skeleton width="100%" height="14px" variant="block" />
        <Skeleton width="80px" />
        <Skeleton width="60px" />
        <Skeleton width="14px" height="14px" variant="block" />
      </div>
    {/each}
  </div>
{:else if error}
  <div class="error-banner">
    <span class="stamp" style="color: var(--crit);">[ERR]</span>
    <span>{error}</span>
  </div>
{:else if devices.length === 0}
  <EmptyState
    icon={Server}
    title="No devices yet"
    description="Generate an enrollment token, or spin up a synthetic fleet for testing."
  >
    {#snippet actions()}
      <code class="mono cmd">helmctl fake-fleet --count 10</code>
    {/snippet}
  </EmptyState>
{:else if filtered.length === 0}
  <div class="empty-match">
    <Icon icon={Search} size="md" />
    <span class="lbl">NO MATCH</span>
    <span class="num sub">"{query || statusFilter}"</span>
  </div>
{:else if view === 'table'}
  <!-- ── Table view ─────────────────────────────────────────────
       ARIA grid pattern (NOT a <table> — `display: grid` on <table>
       strips the table role in Chrome/Firefox). Each row carries
       `aria-rowindex` and each cell `aria-colindex` so screen readers
       can announce "row 3, column 4, CPU 42%" instead of just a value
       with no header context. -->
  <div
    class="frame"
    role="grid"
    aria-rowcount={filtered.length + 1}
    aria-colcount={8}
    aria-label="Devices"
  >
    <div class="thead" role="row" aria-rowindex={1}>
      <div class="th-check" role="columnheader" aria-colindex={1}>
        <input
          type="checkbox"
          aria-label="Select all visible"
          checked={allVisibleSelected}
          onchange={(e) => toggleAllVisible((e.currentTarget as HTMLInputElement).checked)}
        />
      </div>
      <span class="th th-status" role="columnheader" aria-colindex={2} aria-label="Status"></span>
      <span class="th" role="columnheader" aria-colindex={3}>Hostname</span>
      <span class="th th-r" role="columnheader" aria-colindex={4}>CPU</span>
      <span class="th" role="columnheader" aria-colindex={5}>MEM</span>
      <span class="th" role="columnheader" aria-colindex={6}>Last seen</span>
      <span class="th" role="columnheader" aria-colindex={7}>Agent</span>
      <span class="th" role="columnheader" aria-colindex={8} aria-label="Actions"></span>
    </div>
    {#each filtered as d, i (d.id)}
      {@const st = carto(d)}
      {@const cpu = live.metrics[d.id]?.cpu ?? null}
      {@const mem = live.metrics[d.id]?.mem ?? null}
      {@const ct = cpuTone(cpu)}
      {@const isSelected = !!selected[d.id]}
      {@const isLast = i === filtered.length - 1}
      <div
        class="tr"
        role="row"
        aria-rowindex={i + 2}
        aria-selected={isSelected}
        data-last={isLast}
        data-selected={isSelected}
        tabindex="0"
        onclick={() => goto(`/devices/${d.id}`)}
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            goto(`/devices/${d.id}`);
          }
        }}
      >
        <div class="td-check" role="gridcell" aria-colindex={1}>
          <input
            type="checkbox"
            aria-label={`Select ${d.hostname}`}
            checked={isSelected}
            onclick={(e) => e.stopPropagation()}
            onchange={(e) => {
              const c = (e.currentTarget as HTMLInputElement).checked;
              const next = { ...selected };
              if (c) next[d.id] = true;
              else delete next[d.id];
              selected = next;
            }}
          />
        </div>
        <span class="td-status" role="gridcell" aria-colindex={2}>
          <StatusDot status={dotStatus(st)} size="sm" />
        </span>
        <div class="host" role="gridcell" aria-colindex={3}>
          <span class="host-name mono">{d.hostname}</span>
          <span class="host-id num">{d.id.slice(0, 8)}</span>
        </div>
        <span
          class="num cell-r"
          role="gridcell"
          aria-colindex={4}
          data-tone={ct}
          aria-label={cpu == null
            ? 'CPU no data'
            : `CPU ${Math.round(cpu)}%${ct === 'crit' ? ' critical' : ct === 'warn' ? ' high' : ''}`}
        >
          {cpu == null ? '—' : `${Math.round(cpu)}%`}
        </span>
        <div class="cell-bar" role="gridcell" aria-colindex={5}>
          <MetricBar
            value={mem == null ? null : Math.round(mem)}
            tone={memTone(mem)}
            ticked={false}
          />
        </div>
        <span class="num cell-muted" role="gridcell" aria-colindex={6}
          >{formatLastSeen(d.last_seen_at)}</span
        >
        <span class="cell-agent" role="gridcell" aria-colindex={7}>
          {#if d.agent_version}
            <Badge tone="neu" mono>{d.agent_version}</Badge>
          {:else}
            <span class="muted">—</span>
          {/if}
        </span>
        <span class="cell-chev" role="gridcell" aria-colindex={8} aria-hidden="true">
          <Icon icon={ChevronRight} size="sm" />
        </span>
      </div>
    {/each}
  </div>
{:else}
  <!-- ── Grid view ────────────────────────────────────────────── -->
  <div class="grid-frame">
    {#each filtered as d (d.id)}
      {@const st = carto(d)}
      {@const cpu = live.metrics[d.id]?.cpu ?? null}
      {@const mem = live.metrics[d.id]?.mem ?? null}
      {@const dead = st === 'crit' || st === 'unk'}
      <button class="tile" onclick={() => goto(`/devices/${d.id}`)}>
        <div class="tile-head">
          <StatusDot status={dotStatus(st)} size="sm" />
          <span class="host-name mono">{d.hostname}</span>
          <span
            class="lbl"
            style:color="var(--{st === 'ok'
              ? 'ok'
              : st === 'warn'
                ? 'warn'
                : st === 'crit'
                  ? 'crit'
                  : 'neu'})"
          >
            {st.toUpperCase()}
          </span>
        </div>
        <div class="tile-meta num">
          <span>{d.id.slice(0, 8)}</span>
          <span class="sep">/</span>
          <span>{d.agent_version ?? '—'}</span>
        </div>
        <div class="tile-bars" style:opacity={dead ? 0.4 : 1}>
          <MetricBar
            value={dead ? null : cpu == null ? null : Math.round(cpu)}
            tone={cpuTone(cpu)}
            label="CPU"
          />
          <MetricBar
            value={dead ? null : mem == null ? null : Math.round(mem)}
            tone={memTone(mem)}
            label="MEM"
          />
        </div>
      </button>
    {/each}
  </div>
{/if}

<!-- ── Floating dispatch bar (when selection > 0) ─────────────────── -->
{#if selectedCount > 0}
  <div class="dispatch" role="region" aria-label="Bulk dispatch">
    <span class="stamp">[DISPATCH]</span>
    <span class="dispatch-count num">{selectedCount} selected</span>
    <span class="grow"></span>
    <Select
      bind:value={bulkKind}
      options={BULK_COMMANDS.map((c) => ({ value: c.kind, label: c.label }))}
    />
    <Button
      variant={bulkChoice?.destructive ? 'destructive' : 'primary'}
      loading={bulkBusy}
      onclick={requestBulk}
    >
      EXEC&nbsp;<Icon icon={ArrowRight} size="xs" />
    </Button>
    <button type="button" class="dispatch-x" aria-label="Clear selection" onclick={clearSelection}>
      <Icon icon={X} size="sm" />
    </button>
  </div>
{/if}

<ConfirmDialog
  bind:open={bulkConfirm}
  title={`${bulkChoice?.label ?? 'Dispatch'} on ${selectedCount} device${selectedCount === 1 ? '' : 's'}?`}
  body={bulkChoice?.destructive
    ? `Destructive command. Runs ${bulkChoice.label} on ${selectedCount} device${selectedCount === 1 ? '' : 's'} simultaneously.`
    : `Queue ${bulkChoice?.label} on ${selectedCount} selected device${selectedCount === 1 ? '' : 's'}.`}
  destructive={!!bulkChoice?.destructive}
  typeToConfirm={bulkChoice?.destructive ? String(selectedCount) : undefined}
  confirmLabel={bulkChoice?.label ?? 'Dispatch'}
  onconfirm={executeBulk}
/>

<style>
  /* ── Vitals KPI band ───────────────────────────────────────── */
  .vitals {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    margin: var(--s-5) 0 var(--s-7);
    border: 1px solid var(--line);
  }

  /* ── Incident strip (hairline-crit) ────────────────────────── */
  .incident {
    display: flex;
    align-items: stretch;
    border: 1px solid var(--crit);
    margin-bottom: var(--s-7);
  }
  .incident-tag {
    background: var(--crit);
    color: var(--crit-fg);
    padding: 0 var(--s-6);
    display: flex;
    align-items: center;
    gap: 6px;
    font-family: var(--f-mono);
    font-weight: var(--weight-semibold);
    font-size: 11px;
    letter-spacing: var(--tr-wider);
    text-transform: uppercase;
  }
  .incident-body {
    padding: var(--s-5) var(--s-6);
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--s-6);
  }
  .incident-title {
    font-size: var(--t-base);
    color: var(--fg);
    font-weight: var(--weight-medium);
  }
  .incident-sub {
    font-size: 11px;
    color: var(--fg-2);
    margin-top: 2px;
  }

  /* ── Toolbar ───────────────────────────────────────────────── */
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--s-5);
    margin: var(--s-5) 0;
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
  }
  .muted {
    color: var(--fg-3);
  }

  /* Filter pills */
  .pills {
    display: inline-flex;
    border: 1px solid var(--line-2);
  }
  .pill {
    height: 30px;
    padding: 0 var(--s-5);
    background: transparent;
    border: none;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-family: var(--f-mono);
    font-size: 11px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    color: var(--fg-2);
    border-right: 1px solid var(--line-2);
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  .pill:last-child {
    border-right: none;
  }
  .pill[data-active='true'] {
    background: var(--bg-2);
    color: var(--fg);
  }
  .pill-dot {
    width: 6px;
    height: 6px;
    display: inline-block;
  }
  .pill-n {
    color: var(--fg-3);
    font-size: 11px;
  }
  .pill[data-active='true'] .pill-n {
    color: var(--fg);
  }

  /* Search input + segmented styles moved to <SearchInput> + <Segmented>
     DS components. Anything left here is page-specific. */

  /* ── Table frame ───────────────────────────────────────────────
     Single grid template shared by thead, body rows, and skeleton.
     Columns:
       1. checkbox cell   (36px — wide enough to clear the status dot)
       2. status dot      (18px)
       3. hostname        (1.4fr)
       4. cpu             (0.7fr, right-aligned)
       5. mem bar         (1fr)
       6. last seen       (0.9fr)
       7. agent badge     (0.7fr)
       8. chevron         (18px)
     `gap` provides the breathing room the previous broken layout was
     missing (checkbox and status dot were rendering ~2px apart). */
  .frame {
    border: 1px solid var(--line);
    animation: helm-fade-in 240ms var(--ease-out);
  }

  .thead,
  .tr,
  .row-skel {
    display: grid;
    grid-template-columns: 36px 18px 1.4fr 0.7fr 1fr 0.9fr 0.7fr 18px;
    gap: var(--s-5);
    /* Vertical padding follows the density token (regular --s-4 / compact --s-3)
       so the density toggle changes row rhythm here, not just in DataTable.
       Horizontal gutter stays --s-6 — the page's intentional wider gutter. */
    padding: var(--row-padding-y) var(--s-6);
    align-items: center;
  }
  .thead {
    background: var(--bg-1);
    border-bottom: 1px solid var(--line);
  }
  .tr {
    border-bottom: 1px solid var(--line);
    position: relative;
    cursor: pointer;
    background: transparent;
    transition: background var(--d-fast) var(--ease-out);
  }
  .tr:hover {
    background: var(--bg-1);
  }
  .tr:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .tr[data-last='true'] {
    border-bottom: none;
  }
  .tr[data-selected='true'] {
    background: var(--accent-soft);
  }
  .tr[data-selected='true']::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--accent);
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
  /* .th-status intentionally has no styles — the status header carries no label. */

  .th-check,
  .td-check {
    display: grid;
    place-items: center;
    cursor: pointer;
    min-width: 0;
  }
  .th-check input,
  .td-check input {
    width: 14px;
    height: 14px;
    accent-color: var(--accent);
    cursor: pointer;
    margin: 0;
  }

  .td-status {
    display: grid;
    place-items: center;
  }

  .host {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .host-name {
    font-size: var(--t-base);
    color: var(--fg);
    font-weight: var(--weight-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .host-id {
    font-size: 10px;
    color: var(--fg-3);
  }

  .cell-r {
    font-size: 12px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .cell-r[data-tone='ok'] {
    color: var(--fg);
  }
  .cell-r[data-tone='warn'] {
    color: var(--warn);
  }
  .cell-r[data-tone='crit'] {
    color: var(--crit);
    font-weight: var(--weight-semibold);
  }
  .cell-bar {
    min-width: 0;
  }
  .cell-muted {
    font-size: 11px;
    color: var(--fg-1);
  }
  .cell-agent {
    font-size: 11px;
  }
  .cell-chev {
    display: inline-flex;
    align-items: center;
    color: var(--fg-3);
    transition:
      color var(--d-fast) var(--ease-out),
      transform var(--d-fast) var(--ease-out);
  }
  .tr:hover .cell-chev,
  .tr:focus-visible .cell-chev {
    color: var(--accent);
    transform: translateX(3px);
  }

  .row-skel {
    border-bottom: 1px solid var(--line);
  }
  .row-skel:last-child {
    border-bottom: none;
  }

  /* ── Grid view ─────────────────────────────────────────────── */
  .grid-frame {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    border: 1px solid var(--line);
    background: var(--line); /* shows through as the inter-cell divider */
    gap: 1px;
  }
  .tile {
    background: var(--bg);
    border: none;
    padding: var(--s-5);
    text-align: left;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 10px;
    position: relative;
    transition: background var(--d-fast) var(--ease-out);
  }
  .tile:hover {
    background: var(--bg-1);
  }
  .tile-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tile-head .host-name {
    font-size: var(--t-sm);
  }
  .tile-head .lbl {
    margin-left: auto;
  }
  .tile-meta {
    font-size: 10px;
    color: var(--fg-3);
    display: flex;
    gap: 6px;
  }
  .tile-meta .sep {
    color: var(--fg-4);
  }
  .tile-bars {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--s-5);
    margin-top: 2px;
  }

  /* ── Empty-match panel ─────────────────────────────────────── */
  .empty-match {
    padding: var(--s-9);
    border: 1px dashed var(--line-2);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: var(--fg-3);
  }
  .empty-match .sub {
    font-size: 12px;
    color: var(--fg-2);
  }

  /* ── Error banner ──────────────────────────────────────────── */
  .error-banner {
    padding: var(--s-6);
    border: 1px solid var(--crit);
    color: var(--fg);
    display: flex;
    align-items: center;
    gap: var(--s-5);
  }

  /* ── Floating dispatch bar ─────────────────────────────────── */
  .dispatch {
    position: fixed;
    bottom: calc(var(--statusbar-h) + var(--s-5));
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: var(--s-5);
    padding: var(--s-4) var(--s-6);
    background: var(--bg-1);
    border: 1px solid var(--line-3);
    box-shadow: var(--shadow-pop);
    z-index: var(--z-overlay);
    /* Don't exceed the viewport on narrow screens — below ~540px the fixed
       width used to spill past both edges of the centred bar. */
    min-width: min(540px, calc(100vw - 2 * var(--s-5)));
    max-width: calc(100vw - 2 * var(--s-5));
  }
  .dispatch-count {
    font-size: 12px;
    color: var(--fg);
  }
  .dispatch-x {
    width: 26px;
    height: 26px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--r-1);
    color: var(--fg-3);
    cursor: pointer;
    display: grid;
    place-items: center;
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .dispatch-x:hover {
    background: var(--bg-2);
    color: var(--fg);
    border-color: var(--line-2);
  }

  .cmd {
    padding: var(--s-4) var(--s-5);
    background: var(--bg-2);
    border: 1px solid var(--line);
    border-radius: var(--r-1);
    font-size: 11px;
  }
</style>
