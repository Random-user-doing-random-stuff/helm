<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type AuditEntry } from '$lib/api/client';
  import Badge from '$lib/components/Badge.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import Spinner from '$lib/components/Spinner.svelte';
  import { ScrollText } from '@lucide/svelte';

  let entries = $state<AuditEntry[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      entries = await helm.listAudit();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });
</script>

<header class="title-row">
  <h1>Audit log</h1>
  <p class="muted">{entries.length} recent entries — append-only, hash-chained.</p>
</header>

{#if loading}
  <div class="center"><Spinner size="lg" /></div>
{:else if error}
  <p class="error">Error: {error}</p>
{:else if entries.length === 0}
  <EmptyState icon={ScrollText} title="Audit log is empty" description="Actions like login, device enroll, command issue all land here." />
{:else}
  <div class="table-wrap">
    <table>
      <thead>
        <tr>
          <th>ID</th>
          <th>Action</th>
          <th>Target</th>
          <th>Actor</th>
          <th>When</th>
        </tr>
      </thead>
      <tbody>
        {#each entries as e (e.id)}
          <tr>
            <td class="mono">{e.id}</td>
            <td><Badge tone="neutral">{e.action}</Badge></td>
            <td class="mono">
              {#if e.target_type && e.target_id}
                {e.target_type}:{e.target_id.slice(0, 8)}
              {:else}—{/if}
            </td>
            <td class="mono muted">{e.actor_user_id?.slice(0, 8) ?? 'system'}</td>
            <td class="muted">{new Date(e.created_at).toLocaleString()}</td>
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
</style>
