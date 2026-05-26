<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { helm, type Device, type MetricsSeries, type CommandHistory, type CommandKind } from '$lib/api/client';
  import { live } from '$lib/stores/live.svelte';
  import { auth } from '$lib/stores/auth.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Card from '$lib/components/Card.svelte';
  import Chart from '$lib/components/Chart.svelte';
  import Tabs from '$lib/components/Tabs.svelte';
  import Button from '$lib/components/Button.svelte';
  import Select from '$lib/components/Select.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import { ChevronRight } from '@lucide/svelte';

  let device = $state<Device | null>(null);
  let series = $state<MetricsSeries | null>(null);
  let commands = $state<CommandHistory[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let windowMinutes = $state(60);
  let activeTab = $state('charts');

  let confirmOpen = $state(false);
  let pendingKind = $state<CommandKind | null>(null);
  let pendingLabel = $state('');
  let destructiveCmd = $state(false);

  let cmdStatusFilter = $state('');
  let cmdKindFilter = $state('');
  let expanded = $state<Record<string, boolean>>({});

  const deviceId = $derived($page.params.id);

  const filteredCommands = $derived.by(() =>
    commands.filter((c) => {
      if (cmdStatusFilter && c.status !== cmdStatusFilter) return false;
      if (cmdKindFilter && c.kind !== cmdKindFilter) return false;
      return true;
    })
  );

  function toggleExpand(id: string) {
    expanded = { ...expanded, [id]: !expanded[id] };
  }
  function hasDetail(c: CommandHistory) {
    return Boolean(c.stdout || c.stderr || c.error_message);
  }

  const COMMANDS: { kind: CommandKind; label: string; destructive: boolean }[] = [
    { kind: 'reboot', label: 'Reboot', destructive: true },
    { kind: 'shutdown', label: 'Shutdown', destructive: true },
    { kind: 'clear_tmp', label: 'Clear /tmp', destructive: false },
    { kind: 'collect_diagnostics', label: 'Collect diagnostics', destructive: false }
  ];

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

  onMount(() => {
    if (!auth.isAuthenticated) {
      const next = encodeURIComponent($page.url.pathname + $page.url.search);
      goto(`/login?next=${next}`);
      return;
    }
    refresh();
  });

  // Refresh metrics when window changes.
  $effect(() => {
    if (!device) return;
    const win = windowMinutes;
    helm.getMetrics(deviceId, win).then((s) => (series = s)).catch(() => {});
  });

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
      toast.success(`${pendingLabel} queued`, `Command ${r.command_id.slice(0, 8)} dispatched to ${device?.hostname}`);
      pendingKind = null;
      // refresh commands history shortly
      setTimeout(refresh, 500);
    } catch (e) {
      toast.error('Command failed', (e as Error).message);
    }
  }

  function dotStatus(s: string) {
    if (s === 'decommissioned' || s === 'pending') return 'unknown' as const;
    return s as 'online' | 'degraded' | 'critical' | 'offline';
  }

  const liveCpu = $derived(live.metrics[deviceId]?.cpu ?? null);
  const liveMem = $derived(live.metrics[deviceId]?.mem ?? null);
</script>

{#if loading}
  <div class="back-skeleton"><Skeleton width="100px" /></div>
  <header class="title-row">
    <div>
      <Skeleton width="220px" height="28px" variant="block" />
      <div class="meta"><Skeleton width="80px" /><Skeleton width="60px" /><Skeleton width="100px" /></div>
    </div>
    <Skeleton width="100px" height="32px" variant="block" />
  </header>
  <div class="grid" aria-busy="true">
    {#each Array(4) as _, i (i)}
      <div class="chart-skel"><Skeleton width="100%" height="180px" variant="block" /></div>
    {/each}
  </div>
{:else if error}
  <p class="error">Error: {error}</p>
{:else if device}
  <a href="/" class="back">← Back to fleet</a>

  <header class="title-row">
    <div>
      <h1 class="mono">{device.hostname}</h1>
      <div class="meta">
        <StatusDot status={dotStatus(live.statuses[device.id] ?? device.status)} label />
        {#if device.agent_version}<Badge tone="neutral" mono>{device.agent_version}</Badge>{/if}
        {#each Object.entries(device.tags) as [k, v]}
          <Badge tone="brand">{k}:{v}</Badge>
        {/each}
      </div>
    </div>
    <div class="actions">
      <Select
        bind:value={() => String(windowMinutes), (v) => (windowMinutes = parseInt(v, 10))}
        options={[
          { value: '5', label: '5 min' },
          { value: '60', label: '1 h' },
          { value: '360', label: '6 h' },
          { value: '1440', label: '24 h' }
        ]}
      />
    </div>
  </header>

  <Tabs
    bind:active={activeTab}
    tabs={[
      { id: 'charts', label: 'Metrics' },
      { id: 'commands', label: `Commands (${commands.length})` },
      { id: 'info', label: 'Info' }
    ]}
  >
    {#snippet panel(id)}
      {#if id === 'charts'}
        {@const ts = series?.ts ?? []}
        <div class="grid">
          <Card title="CPU" subtitle={liveCpu != null ? `${liveCpu.toFixed(1)}% live` : undefined}>
            <Chart timestamps={ts} values={series?.cpu_pct ?? []} label="CPU %" unit="pct" />
          </Card>
          <Card title="Memory" subtitle={liveMem != null ? `${liveMem.toFixed(1)}% live` : undefined}>
            <Chart timestamps={ts} values={series?.mem_pct ?? []} label="Memory %" unit="pct" />
          </Card>
          <Card title="Disk">
            <Chart timestamps={ts} values={series?.disk_pct ?? []} label="Disk %" unit="pct" />
          </Card>
          <Card title="Temperature">
            <Chart timestamps={ts} values={series?.temp_cpu_c ?? []} label="Temp °C" unit="temp" />
          </Card>
        </div>
      {:else if id === 'commands'}
        <Card padding="none">
          <div class="cmd-actions">
            {#each COMMANDS as c (c.kind)}
              <Button
                variant={c.destructive ? 'destructive' : 'secondary'}
                size="sm"
                onclick={() => requestCommand(c.kind, c.label, c.destructive)}
              >
                {c.label}
              </Button>
            {/each}
          </div>

          {#if commands.length === 0}
            <div class="empty-cmds"><EmptyState title="No commands yet" description="Use the buttons above to dispatch one." /></div>
          {:else}
            <div class="cmd-filters">
              <Select
                bind:value={cmdStatusFilter}
                options={[
                  { value: '', label: 'Any status' },
                  { value: 'pending', label: 'pending' },
                  { value: 'dispatched', label: 'dispatched' },
                  { value: 'acked', label: 'acked' },
                  { value: 'running', label: 'running' },
                  { value: 'succeeded', label: 'succeeded' },
                  { value: 'failed', label: 'failed' },
                  { value: 'timeout', label: 'timeout' },
                  { value: 'cancelled', label: 'cancelled' }
                ]}
              />
              <Select
                bind:value={cmdKindFilter}
                options={[
                  { value: '', label: 'Any kind' },
                  ...COMMANDS.map((c) => ({ value: c.kind, label: c.label }))
                ]}
              />
              <span class="filter-count muted">{filteredCommands.length} of {commands.length}</span>
            </div>

            {#if filteredCommands.length === 0}
              <div class="empty-cmds"><EmptyState title="No commands match" description="Loosen the filter to see more." /></div>
            {:else}
              <table>
                <thead>
                  <tr>
                    <th class="expand-col"></th>
                    <th>Kind</th>
                    <th>Status</th>
                    <th>Exit</th>
                    <th>Issued</th>
                    <th>Completed</th>
                  </tr>
                </thead>
                <tbody>
                  {#each filteredCommands as c (c.id)}
                    {@const open = !!expanded[c.id]}
                    {@const detail = hasDetail(c)}
                    <tr class="cmd-row" data-expandable={detail}
                        onclick={() => detail && toggleExpand(c.id)}>
                      <td class="expand-col">
                        {#if detail}
                          <button
                            type="button"
                            class="expand-btn"
                            data-open={open}
                            aria-label={open ? 'Collapse output' : 'Expand output'}
                            aria-expanded={open}
                            onclick={(e: MouseEvent) => { e.stopPropagation(); toggleExpand(c.id); }}
                          >
                            <Icon icon={ChevronRight} size="sm" />
                          </button>
                        {/if}
                      </td>
                      <td>{c.kind}</td>
                      <td>
                        <Badge tone={c.status === 'succeeded' ? 'success' : c.status === 'failed' || c.status === 'timeout' ? 'danger' : c.status === 'running' || c.status === 'dispatched' ? 'info' : 'neutral'}>
                          {c.status}
                        </Badge>
                      </td>
                      <td class="mono">{c.exit_code ?? '—'}</td>
                      <td class="muted">{new Date(c.created_at).toLocaleString()}</td>
                      <td class="muted">{c.completed_at ? new Date(c.completed_at).toLocaleString() : '—'}</td>
                    </tr>
                    {#if open && detail}
                      <tr class="detail-row">
                        <td></td>
                        <td colspan="5">
                          {#if c.error_message}
                            <div class="stream">
                              <div class="stream-label err">error</div>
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
                              <div class="stream-label err">stderr</div>
                              <pre class="stream-body mono">{c.stderr}</pre>
                            </div>
                          {/if}
                        </td>
                      </tr>
                    {/if}
                  {/each}
                </tbody>
              </table>
            {/if}
          {/if}
        </Card>
      {:else if id === 'info'}
        <Card>
          <dl>
            <dt>Device ID</dt>     <dd class="mono">{device.id}</dd>
            <dt>Hostname</dt>      <dd class="mono">{device.hostname}</dd>
            <dt>Status</dt>        <dd>{device.status}</dd>
            <dt>Agent version</dt> <dd>{device.agent_version ?? '—'}</dd>
            <dt>Last seen</dt>     <dd>{device.last_seen_at ? new Date(device.last_seen_at).toLocaleString() : 'never'}</dd>
            <dt>Tags</dt>          <dd class="tags">{#each Object.entries(device.tags) as [k, v]}<Badge tone="brand">{k}:{v}</Badge>{:else}<span class="muted">none</span>{/each}</dd>
          </dl>
        </Card>
      {/if}
    {/snippet}
  </Tabs>

  <ConfirmDialog
    bind:open={confirmOpen}
    title={`${pendingLabel}?`}
    body={`This will run ${pendingLabel} on ${device.hostname}.`}
    confirmLabel={pendingLabel}
    destructive={destructiveCmd}
    typeToConfirm={destructiveCmd ? device.hostname : undefined}
    onconfirm={executeCommand}
  />
{/if}

<style>
  .back {
    display: inline-block;
    color: var(--color-text-secondary);
    text-decoration: none;
    font-size: var(--text-sm);
    margin-bottom: var(--space-3);
  }
  .back:hover { color: var(--color-text-primary); }
  .title-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }
  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-2);
    flex-wrap: wrap;
  }
  .actions { display: flex; gap: var(--space-2); }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(360px, 1fr));
    gap: var(--space-4);
  }
  .cmd-actions {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    padding: var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border-default);
    background: var(--color-bg-subtle);
  }
  .cmd-filters {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    padding: var(--space-3) var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  .filter-count { font-size: var(--text-xs); margin-left: auto; }
  .empty-cmds { padding: var(--space-4); }
  .cmd-row[data-expandable='true'] { cursor: pointer; }
  .cmd-row[data-expandable='true']:hover td { background: var(--color-bg-subtle); }
  .expand-col { width: 36px; padding-left: var(--space-3); padding-right: 0; }
  .expand-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: none;
    background: transparent;
    color: var(--color-text-tertiary);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: transform var(--duration-fast), background var(--duration-fast), color var(--duration-fast);
  }
  .expand-btn:hover { background: var(--color-bg-muted); color: var(--color-text-primary); }
  .expand-btn[data-open='true'] { transform: rotate(90deg); color: var(--color-text-primary); }
  .detail-row td { padding: var(--space-3) var(--space-4) var(--space-4); background: var(--color-bg-subtle); }
  .stream + .stream { margin-top: var(--space-3); }
  .stream-label {
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--color-text-tertiary);
    margin-bottom: var(--space-1);
  }
  .stream-label.err { color: var(--color-status-critical); }
  .stream-body {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    font-size: var(--text-xs);
    line-height: var(--leading-base);
    max-height: 320px;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
    color: var(--color-text-primary);
  }
  .back-skeleton { margin-bottom: var(--space-3); }
  .chart-skel {
    padding: var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
  }
  table { width: 100%; border-collapse: collapse; font-size: var(--text-sm); }
  th, td {
    text-align: left;
    padding: var(--space-2) var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  th {
    background: var(--color-bg-subtle);
    font-weight: var(--weight-semibold);
    color: var(--color-text-secondary);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  tr:last-child td { border-bottom: none; }
  .muted { color: var(--color-text-tertiary); }
  dl {
    display: grid;
    grid-template-columns: 140px 1fr;
    gap: var(--space-2) var(--space-4);
    margin: 0;
    font-size: var(--text-sm);
  }
  dt { color: var(--color-text-tertiary); }
  dd { margin: 0; color: var(--color-text-primary); }
  .tags { display: flex; gap: var(--space-2); flex-wrap: wrap; }
  .error { color: var(--color-status-critical); }
</style>
