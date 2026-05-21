<script lang="ts">
  import type { Snippet } from 'svelte';

  type Padding = 'none' | 'sm' | 'md' | 'lg';

  let {
    padding = 'md',
    title,
    subtitle,
    actions,
    children
  }: {
    padding?: Padding;
    title?: string;
    subtitle?: string;
    actions?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="card" data-padding={padding}>
  {#if title || subtitle || actions}
    <header>
      <div class="head-text">
        {#if title}<h3>{title}</h3>{/if}
        {#if subtitle}<p class="sub">{subtitle}</p>{/if}
      </div>
      {#if actions}<div class="actions">{@render actions()}</div>{/if}
    </header>
  {/if}
  <div class="body">{@render children()}</div>
</section>

<style>
  .card {
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-4) 0;
  }
  h3 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    color: var(--color-text-primary);
  }
  .sub {
    margin: var(--space-1) 0 0;
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
  }
  .actions { display: flex; gap: var(--space-2); flex-shrink: 0; }
  .body { }
  .card[data-padding='none'] .body { padding: 0; }
  .card[data-padding='sm'] .body { padding: var(--space-3); }
  .card[data-padding='md'] .body { padding: var(--space-4); }
  .card[data-padding='lg'] .body { padding: var(--space-6); }
</style>
