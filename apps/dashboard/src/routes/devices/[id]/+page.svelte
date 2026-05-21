<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import { helm, type Device, type MetricsSeries, type CommandHistory, type CommandKind } from '$lib/api/client';
  import { live } from '$lib/stores/live.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import Card from '$lib/components/Card.svelte';
  import Chart from '$lib/components/Chart.svelte';
  import Tabs from '$lib/components/Tabs.svelte';
  import Button from '$lib/components/Button.svelte';
  import Select from '$lib/components/Select.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';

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

  const deviceId = $derived($page.params.id);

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

  onMount(refresh);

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
  <div class="center"><Spinner size="lg" /></div>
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
            <table>
              <thead>
                <tr>
                  <th>Kind</th>
                  <th>Status</th>
                  <th>Exit</th>
                  <th>Issued</th>
                  <th>Completed</th>
                </tr>
              </thead>
              <tbody>
                {#each commands as c (c.id)}
                  <tr>
                    <td>{c.kind}</td>
                    <td>
                      <Badge tone={c.status === 'succeeded' ? 'success' : c.status === 'failed' ? 'danger' : c.status === 'running' || c.status === 'dispatched' ? 'info' : 'neutral'}>
                        {c.status}
                      </Badge>
                    </td>
                    <td class="mono">{c.exit_code ?? '—'}</td>
                    <td class="muted">{new Date(c.created_at).toLocaleString()}</td>
                    <td class="muted">{c.completed_at ? new Date(c.completed_at).toLocaleString() : '—'}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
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
  .center { display: flex; justify-content: center; padding: var(--space-12); }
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
  .empty-cmds { padding: var(--space-4); }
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
