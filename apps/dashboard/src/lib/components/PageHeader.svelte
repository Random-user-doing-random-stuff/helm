<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Editorial page header — display-faced title, optional eyebrow stamp
   * above, description below, optional `actions` slot on the right.
   *
   * Matches the cartography topbar's title weight + tracking. Used by
   * pages that DON'T rely on the global +layout topbar (currently just
   * the design-system gallery; can also be used standalone if a page
   * ever needs its own header on a chrome-less route).
   */
  let {
    title,
    description,
    eyebrow,
    actions,
  }: {
    title: string;
    description?: string;
    eyebrow?: Snippet;
    actions?: Snippet;
  } = $props();
</script>

<header class="ph">
  <div class="ph-text">
    {#if eyebrow}
      <div class="ph-eyebrow stamp">{@render eyebrow()}</div>
    {/if}
    <h1 class="h-1 ph-title">{title}</h1>
    {#if description}<p class="ph-desc">{description}</p>{/if}
  </div>
  {#if actions}
    <div class="ph-actions">{@render actions()}</div>
  {/if}
</header>

<style>
  .ph {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-6);
    flex-wrap: wrap;
    margin-bottom: var(--s-7);
    padding-bottom: var(--s-5);
    border-bottom: 1px solid var(--line);
  }
  .ph-text {
    min-width: 0;
    max-width: 720px;
  }
  .ph-eyebrow {
    color: var(--fg-3);
    margin-bottom: var(--s-3);
  }
  .ph-title {
    font-size: var(--t-3xl);
    letter-spacing: -0.025em;
  }
  .ph-desc {
    margin: var(--s-3) 0 0;
    color: var(--fg-1);
    font-size: var(--t-base);
    line-height: 1.5;
  }
  .ph-actions {
    display: flex;
    gap: var(--s-3);
    align-items: center;
  }
</style>
