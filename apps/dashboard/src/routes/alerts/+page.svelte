<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type Alert } from '$lib/api/client';
  import Badge from '$lib/components/Badge.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import { Bell } from '@lucide/svelte';

  let alerts = $state<Alert[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      alerts = await helm.listAlerts();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  function tone(severity: string) {
    return severity === 'critical' || severity === 'error' ? 'danger'
      : severity === 'warn' ? 'warn'
      : 'info';
  }
</script>

<header class="title-row">
  <h1>Alerts</h1>
  <p class="muted">{alerts.length} recent</p>
</header>

{#if loading}
  <div class="center"><Spinner size="lg" /></div>
{:else if error}
  <p class="error">Error: {error}</p>
{:else if alerts.length === 0}
  <EmptyState icon={Bell} title="No alerts" description="Define alert rules in helm.alert_rules to start seeing alerts here." />
{:else}
  <div class="table-wrap">
    <table>
      <thead>
        <tr>
          <th>Severity</th>
          <th>Title</th>
          <th>Device</th>
          <th>State</th>
          <th>Value</th>
          <th>Fired</th>
          <th>Resolved</th>
        </tr>
      </thead>
      <tbody>
        {#each alerts as a (a.id)}
          <tr>
            <td><Badge tone={tone(a.severity)}>{a.severity}</Badge></td>
            <td>{a.title}</td>
            <td class="mono"><a href="/devices/{a.device_id}">{a.device_id.slice(0, 8)}…</a></td>
            <td>
              <Badge tone={a.state === 'firing' ? 'danger' : a.state === 'resolved' ? 'success' : 'neutral'}>
                {a.state}
              </Badge>
            </td>
            <td class="mono">{a.trigger_value?.toFixed(1) ?? '—'}</td>
            <td class="muted">{new Date(a.fired_at).toLocaleString()}</td>
            <td class="muted">{a.resolved_at ? new Date(a.resolved_at).toLocaleString() : '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<style>
  .title-row { display: flex; align-items: baseline; gap: var(--space-3); margin-bottom: var(--space-4); }
  h1 { margin: 0; font-size: var(--text-xl); font-weight: var(--weight-semibold); }
  .muted { color: var(--color-text-tertiary); font-size: var(--text-sm); margin: 0; }
  .center { display: flex; justify-content: center; padding: var(--space-12); }
  .error { color: var(--color-status-critical); }
  .table-wrap { background: var(--color-bg-surface); border: var(--border-width) solid var(--color-border-default); border-radius: var(--radius-lg); overflow: hidden; }
  table { width: 100%; border-collapse: collapse; font-size: var(--text-sm); }
  th, td { text-align: left; padding: var(--space-2) var(--space-3); border-bottom: var(--border-width) solid var(--color-border-default); }
  th { background: var(--color-bg-subtle); font-weight: var(--weight-semibold); color: var(--color-text-secondary); font-size: var(--text-xs); text-transform: uppercase; letter-spacing: 0.04em; }
  tr:last-child td { border-bottom: none; }
  a { color: var(--color-brand-600); text-decoration: none; }
  a:hover { text-decoration: underline; }
</style>
