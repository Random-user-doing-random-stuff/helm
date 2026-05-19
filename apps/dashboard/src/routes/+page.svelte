<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type Device } from '$lib/api/client';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import MetricGauge from '$lib/components/MetricGauge.svelte';
  import Badge from '$lib/components/Badge.svelte';

  let devices = $state<Device[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  // Synthetic live metrics keyed by device id. Replaced by WS feed in prod.
  let metrics = $state<Record<string, { cpu: number; mem: number; disk: number; temp: number }>>({});

  onMount(async () => {
    try {
      devices = await helm.listDevices();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  const kpis = $derived({
    online: devices.filter((d) => d.status === 'online').length,
    degraded: devices.filter((d) => d.status === 'degraded').length,
    critical: devices.filter((d) => d.status === 'critical').length,
    offline: devices.filter((d) => d.status === 'offline').length
  });
</script>

<section class="kpis">
  <article><StatusDot status="online" />  <strong>{kpis.online}</strong> online</article>
  <article><StatusDot status="degraded" /> <strong>{kpis.degraded}</strong> degraded</article>
  <article><StatusDot status="critical" /> <strong>{kpis.critical}</strong> critical</article>
  <article><StatusDot status="offline" />  <strong>{kpis.offline}</strong> offline</article>
</section>

{#if loading}
  <p>Loading…</p>
{:else if error}
  <p class="error">Error: {error}</p>
{:else if devices.length === 0}
  <div class="empty">
    <p>No devices yet.</p>
    <p>Generate an enrollment token with <code class="mono">helmctl enroll --tenant dev</code>.</p>
  </div>
{:else}
  <table>
    <thead>
      <tr>
        <th>Hostname</th>
        <th>Status</th>
        <th>CPU</th>
        <th>Memory</th>
        <th>Disk</th>
        <th>Last seen</th>
        <th>Agent</th>
      </tr>
    </thead>
    <tbody>
      {#each devices as d (d.id)}
        {@const m = metrics[d.id] ?? { cpu: 0, mem: 0, disk: 0, temp: 0 }}
        <tr>
          <td class="mono">{d.hostname}</td>
          <td><StatusDot status={d.status === 'decommissioned' || d.status === 'pending' ? 'unknown' : d.status} label /></td>
          <td><MetricGauge value={m.cpu} kind="cpu" /></td>
          <td><MetricGauge value={m.mem} kind="mem" /></td>
          <td><MetricGauge value={m.disk} kind="disk" /></td>
          <td class="muted">{d.last_seen_at ?? '—'}</td>
          <td>{#if d.agent_version}<Badge tone="neutral" mono>{d.agent_version}</Badge>{:else}—{/if}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}

<style>
  .kpis {
    display: flex;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }
  .kpis article {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
  }
  .kpis strong {
    color: var(--color-text-primary);
    font-size: var(--text-md);
    font-variant-numeric: tabular-nums;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
    overflow: hidden;
    font-size: var(--text-sm);
  }
  th,
  td {
    text-align: left;
    padding: var(--space-2) var(--space-3);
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
  tr:last-child td {
    border-bottom: none;
  }
  tr:hover td {
    background: var(--color-bg-subtle);
  }
  .muted {
    color: var(--color-text-tertiary);
  }
  .empty {
    padding: var(--space-8);
    text-align: center;
    color: var(--color-text-secondary);
  }
  .error {
    color: var(--color-status-critical);
  }
</style>
