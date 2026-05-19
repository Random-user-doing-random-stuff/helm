<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/stores';
  import { helm, type Device } from '$lib/api/client';
  import StatusDot from '$lib/components/StatusDot.svelte';
  import Badge from '$lib/components/Badge.svelte';

  let device = $state<Device | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      device = await helm.getDevice($page.params.id);
    } catch (e) {
      error = (e as Error).message;
    }
  });
</script>

{#if error}
  <p class="error">Error: {error}</p>
{:else if !device}
  <p>Loading…</p>
{:else}
  <header>
    <h1 class="mono">{device.hostname}</h1>
    <StatusDot status={device.status === 'decommissioned' || device.status === 'pending' ? 'unknown' : device.status} label size="lg" />
  </header>
  <dl>
    <dt>ID</dt><dd class="mono">{device.id}</dd>
    <dt>Agent</dt><dd>{#if device.agent_version}<Badge mono>{device.agent_version}</Badge>{:else}—{/if}</dd>
    <dt>Last seen</dt><dd>{device.last_seen_at ?? '—'}</dd>
    <dt>Tags</dt><dd>{#each Object.entries(device.tags) as [k, v]}<Badge tone="brand">{k}:{v}</Badge>{/each}</dd>
  </dl>
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--space-6);
  }
  h1 {
    margin: 0;
    font-size: var(--text-xl);
  }
  dl {
    display: grid;
    grid-template-columns: 140px 1fr;
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }
  dt {
    color: var(--color-text-tertiary);
  }
  dd {
    margin: 0;
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .error {
    color: var(--color-status-critical);
  }
</style>
