<script lang="ts">
  import { onMount } from 'svelte';
  import { helm, type Tenant } from '$lib/api/client';
  import Card from '$lib/components/Card.svelte';
  import Badge from '$lib/components/Badge.svelte';
  import ProgressBar from '$lib/components/ProgressBar.svelte';
  import Banner from '$lib/components/Banner.svelte';
  import Skeleton from '$lib/components/Skeleton.svelte';

  let tenant = $state<Tenant | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      tenant = await helm.currentTenant();
    } catch (e) {
      error = (e as Error).message;
    } finally {
      loading = false;
    }
  });

  const utilization = $derived(
    tenant ? Math.min(1, tenant.device_count / Math.max(1, tenant.max_devices)) : 0,
  );
  const utilTone = $derived<'success' | 'warn' | 'danger'>(
    utilization < 0.7 ? 'success' : utilization < 0.9 ? 'warn' : 'danger',
  );
</script>

<header class="title-row">
  <div>
    <a href="/settings" class="back">← Settings</a>
    <h1>Tenant</h1>
    <p class="muted">
      Read-only view of the active workspace. Multi-tenant switching needs a
      <code class="mono">user_tenants</code> join table; tracked on the roadmap.
    </p>
  </div>
</header>

{#if loading}
  <div class="cards">
    <Card><Skeleton width="60%" /></Card>
    <Card><Skeleton width="40%" /></Card>
  </div>
{:else if error}
  <Banner kind="error" title="Could not load tenant">{error}</Banner>
{:else if tenant}
  <div class="cards">
    <Card title={tenant.name} subtitle={`slug: ${tenant.slug}`}>
      <dl>
        <dt>Plan</dt>
        <dd><Badge tone="brand">{tenant.plan}</Badge></dd>
        <dt>Tenant ID</dt>
        <dd class="mono">{tenant.id}</dd>
        <dt>Created</dt>
        <dd>{new Date(tenant.created_at).toLocaleString()}</dd>
      </dl>
    </Card>

    <Card title="Device usage" subtitle={`${tenant.device_count} of ${tenant.max_devices}`}>
      <div class="usage">
        <ProgressBar value={tenant.device_count} max={tenant.max_devices} tone={utilTone} />
        <p class="muted small">
          {tenant.max_devices - tenant.device_count} slot{tenant.max_devices -
            tenant.device_count ===
          1
            ? ''
            : 's'} remaining
          {#if utilization >= 0.9}— close to quota{/if}
        </p>
      </div>
    </Card>
  </div>
{/if}

<style>
  .title-row {
    margin-bottom: var(--space-6);
  }
  .back {
    color: var(--color-text-secondary);
    font-size: var(--text-sm);
    text-decoration: none;
  }
  .back:hover {
    color: var(--color-text-primary);
  }
  h1 {
    margin: var(--space-1) 0 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
  }
  .muted {
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
    margin: var(--space-2) 0 0;
    max-width: 600px;
  }
  .small {
    font-size: var(--text-xs);
    margin: var(--space-2) 0 0;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--space-4);
  }
  dl {
    display: grid;
    grid-template-columns: 120px 1fr;
    gap: var(--space-2) var(--space-4);
    margin: 0;
    font-size: var(--text-sm);
  }
  dt {
    color: var(--color-text-tertiary);
  }
  dd {
    margin: 0;
    color: var(--color-text-primary);
  }
  .usage {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
</style>
