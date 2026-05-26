<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { helm, type Device, type CommandKind } from '$lib/api/client';
  import { live } from '$lib/stores/live.svelte';
  import { auth } from '$lib/stores/auth.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import MetricGauge from '$lib/components/MetricGauge.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import KpiCard from '$lib/components/KpiCard.svelte';
  import FilterBar from '$lib/components/FilterBar.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import Checkbox from '$lib/components/Checkbox.svelte';
  import Button from '$lib/components/Button.svelte';
  import Select from '$lib/components/Select.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import { CircleCheck, AlertTriangle, CircleAlert, CircleDashed, Server, X } from '@lucide/svelte';

  let devices = $state<Device[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let query = $state('');
  let statusFilter = $state('');

  // Multi-select state. Plain Record so reactivity tracks it; ids are
  // device.id strings.
  let selected = $state<Record<string, boolean>>({});

  // Bulk command UI state.
  let bulkKind = $state<CommandKind>('collect_diagnostics');
  let bulkBusy = $state(false);
  let bulkConfirm = $state(false);

  onMount(async () => {
    if (!auth.isAuthenticated) {
      const next = encodeURIComponent($page.url.pathname + $page.url.search);
      goto(`/login?next=${next}`);
      return;
    }
    try {
      devices = await helm.listDevices();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  function effectiveStatus(d: Device) {
    return live.statuses[d.id] ?? d.status;
  }
  function dotStatus(s: string) {
    if (s === 'decommissioned' || s === 'pending') return 'unknown' as const;
    return s as 'online' | 'degraded' | 'critical' | 'offline';
  }

  const kpis = $derived.by(() => {
    const counts = { online: 0, degraded: 0, critical: 0, offline: 0 };
    for (const d of devices) {
      const s = effectiveStatus(d);
      if (s in counts) (counts as Record<string, number>)[s]++;
    }
    return counts;
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return devices.filter((d) => {
      if (q) {
        const hay = `${d.hostname} ${d.agent_version ?? ''} ${Object.entries(d.tags).map(([k, v]) => `${k}=${v}`).join(' ')}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      if (statusFilter) {
        if (effectiveStatus(d) !== statusFilter) return false;
      }
      return true;
    });
  });

  const selectedIds = $derived(
    Object.entries(selected).filter(([, v]) => v).map(([k]) => k)
  );
  const selectedCount = $derived(selectedIds.length);

  // Header checkbox state derives from the currently-filtered view.
  const allVisibleSelected = $derived(
    filtered.length > 0 && filtered.every((d) => selected[d.id])
  );
  const someVisibleSelected = $derived(
    filtered.some((d) => selected[d.id]) && !allVisibleSelected
  );

  function toggleAllVisible(checked: boolean) {
    const next = { ...selected };
    for (const d of filtered) {
      if (checked) next[d.id] = true;
      else delete next[d.id];
    }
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
    { kind: 'shutdown', label: 'Shutdown', destructive: true }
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
        toast.success(
          `${bulkChoice.label} queued`,
          `${r.queued} of ${selectedCount} device${selectedCount === 1 ? '' : 's'}`
        );
      } else {
        toast.error(
          `${r.failed} of ${selectedCount} failed`,
          `Queued ${r.queued}. See the device commands tab for details.`
        );
      }
      clearSelection();
    } catch (e) {
      toast.error('Bulk dispatch failed', (e as Error).message);
    } finally {
      bulkBusy = false;
    }
  }
</script>

<header class="title-row">
  <h1>Fleet</h1>
  <p class="muted">{devices.length} {devices.length === 1 ? 'device' : 'devices'}</p>
</header>

<section class="kpis">
  <KpiCard label="Online" value={kpis.online} icon={CircleCheck} tone="success"
    onclick={() => (statusFilter = statusFilter === 'online' ? '' : 'online')} />
  <KpiCard label="Degraded" value={kpis.degraded} icon={AlertTriangle} tone="warn"
    onclick={() => (statusFilter = statusFilter === 'degraded' ? '' : 'degraded')} />
  <KpiCard label="Critical" value={kpis.critical} icon={CircleAlert} tone="danger"
    onclick={() => (statusFilter = statusFilter === 'critical' ? '' : 'critical')} />
  <KpiCard label="Offline" value={kpis.offline} icon={CircleDashed} tone="neutral"
    onclick={() => (statusFilter = statusFilter === 'offline' ? '' : 'offline')} />
</section>

<FilterBar
  bind:query
  placeholder="Search hostname, tag, version…"
  selects={[
    {
      id: 'status',
      label: 'Any status',
      value: statusFilter,
      options: [
        { value: 'online', label: 'Online' },
        { value: 'degraded', label: 'Degraded' },
        { value: 'critical', label: 'Critical' },
        { value: 'offline', label: 'Offline' }
      ]
    }
  ]}
  onselect={(id, v) => { if (id === 'status') statusFilter = v; }}
  onreset={() => { statusFilter = ''; }}
/>

{#if loading}
  <div class="table-wrap" aria-busy="true" aria-live="polite">
    <table>
      <thead>
        <tr>
          <th class="select-col"></th>
          <th class="hostname">Hostname</th>
          <th>Status</th>
          <th>CPU</th>
          <th>Memory</th>
          <th>Last seen</th>
          <th>Agent</th>
        </tr>
      </thead>
      <tbody>
        {#each Array(6) as _, i (i)}
          <tr class="skeleton-row">
            <td><Skeleton width="16px" height="16px" variant="block" /></td>
            <td><Skeleton width="160px" /></td>
            <td><Skeleton width="72px" /></td>
            <td><Skeleton width="100%" height="14px" variant="block" /></td>
            <td><Skeleton width="100%" height="14px" variant="block" /></td>
            <td><Skeleton width="80px" /></td>
            <td><Skeleton width="48px" /></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else if error}
  <p class="error">Error: {error}</p>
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
  <EmptyState icon={Server} title="No devices match" description="Try a different search or clear the filter." />
{:else}
  <div class="table-wrap">
    <table>
      <thead>
        <tr>
          <th class="select-col">
            <Checkbox
              checked={allVisibleSelected}
              indeterminate={someVisibleSelected}
              label="Select all visible"
              hideLabel
              onchange={(c) => toggleAllVisible(c)}
            />
          </th>
          <th class="hostname">Hostname</th>
          <th>Status</th>
          <th>CPU</th>
          <th>Memory</th>
          <th>Last seen</th>
          <th>Agent</th>
        </tr>
      </thead>
      <tbody>
        {#each filtered as d (d.id)}
          {@const m = live.metrics[d.id]}
          {@const cpu = m?.cpu ?? 0}
          {@const mem = m?.mem ?? 0}
          {@const s = effectiveStatus(d)}
          {@const isSelected = !!selected[d.id]}
          <tr
            onclick={() => goto(`/devices/${d.id}`)}
            tabindex="0"
            data-selected={isSelected}
          >
            <td class="select-col" onclick={(e) => e.stopPropagation()}>
              <Checkbox
                checked={isSelected}
                label={`Select ${d.hostname}`}
                hideLabel
                onchange={(c) => {
                  const next = { ...selected };
                  if (c) next[d.id] = true;
                  else delete next[d.id];
                  selected = next;
                }}
              />
            </td>
            <td class="hostname mono">{d.hostname}</td>
            <td><StatusDot status={dotStatus(s)} label /></td>
            <td><MetricGauge value={cpu} kind="cpu" /></td>
            <td><MetricGauge value={mem} kind="mem" /></td>
            <td class="muted">{d.last_seen_at ? new Date(d.last_seen_at).toLocaleTimeString() : '—'}</td>
            <td>{#if d.agent_version}<Badge tone="neutral" mono>{d.agent_version}</Badge>{:else}<span class="muted">—</span>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

{#if selectedCount > 0}
  <div class="bulk-bar" role="region" aria-label="Bulk actions">
    <div class="bulk-count">
      <strong>{selectedCount}</strong> device{selectedCount === 1 ? '' : 's'} selected
    </div>
    <div class="bulk-actions">
      <Select
        bind:value={bulkKind}
        options={BULK_COMMANDS.map((c) => ({ value: c.kind, label: c.label }))}
      />
      <Button
        variant={bulkChoice?.destructive ? 'destructive' : 'primary'}
        loading={bulkBusy}
        onclick={requestBulk}
      >
        Dispatch
      </Button>
      <button type="button" class="bulk-clear" aria-label="Clear selection" onclick={clearSelection}>
        <Icon icon={X} size="sm" />
      </button>
    </div>
  </div>
{/if}

<ConfirmDialog
  bind:open={bulkConfirm}
  title={`${bulkChoice?.label ?? 'Dispatch'} on ${selectedCount} device${selectedCount === 1 ? '' : 's'}?`}
  body={bulkChoice?.destructive
    ? `This is a DESTRUCTIVE command. It will run ${bulkChoice.label} on ${selectedCount} device${selectedCount === 1 ? '' : 's'} simultaneously.`
    : `Queue ${bulkChoice?.label} on the ${selectedCount} selected device${selectedCount === 1 ? '' : 's'}.`}
  destructive={!!bulkChoice?.destructive}
  typeToConfirm={bulkChoice?.destructive ? String(selectedCount) : undefined}
  confirmLabel={bulkChoice?.label ?? 'Dispatch'}
  onconfirm={executeBulk}
/>

<style>
  .title-row {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .muted { color: var(--color-text-tertiary); font-size: var(--text-sm); margin: 0; }
  .kpis {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: var(--space-3);
    margin-bottom: var(--space-5);
  }
  .table-wrap {
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }
  th, td {
    text-align: left;
    padding: var(--row-padding-y) var(--row-padding-x);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  th {
    background: var(--color-bg-subtle);
    font-weight: var(--weight-semibold);
    color: var(--color-text-secondary);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    position: sticky;
    top: 0;
    z-index: var(--z-sticky);
  }
  .select-col { width: 36px; padding-right: 0; }
  td.hostname { font-weight: var(--weight-medium); color: var(--color-text-primary); }
  tr:last-child td { border-bottom: none; }
  tbody tr {
    cursor: pointer;
    transition: background var(--duration-fast);
  }
  tbody tr:hover td { background: var(--color-bg-subtle); }
  tbody tr:focus-visible { outline: 2px solid var(--color-brand-600); outline-offset: -2px; }
  tbody tr[data-selected='true'] td { background: var(--color-brand-50); }
  tbody tr[data-selected='true']:hover td { background: var(--color-brand-100); }
  tbody tr.skeleton-row { cursor: default; }
  tbody tr.skeleton-row:hover td { background: transparent; }
  .error { color: var(--color-status-critical); }
  .cmd {
    padding: var(--space-2) var(--space-3);
    background: var(--color-bg-subtle);
    border-radius: var(--radius-md);
    font-size: var(--text-xs);
  }

  .bulk-bar {
    position: fixed;
    bottom: var(--space-5);
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-lg);
    z-index: var(--z-modal);
  }
  .bulk-count { font-size: var(--text-sm); color: var(--color-text-primary); }
  .bulk-count strong { color: var(--color-brand-600); font-size: var(--text-md); }
  .bulk-actions { display: flex; align-items: center; gap: var(--space-2); }
  .bulk-clear {
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: var(--radius-sm);
    color: var(--color-text-tertiary);
    cursor: pointer;
  }
  .bulk-clear:hover { background: var(--color-bg-subtle); color: var(--color-text-primary); }
</style>
