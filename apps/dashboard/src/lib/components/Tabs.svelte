<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tab = { id: string; label: string };

  let {
    tabs,
    active = $bindable<string>(),
    panel
  }: {
    tabs: Tab[];
    active?: string;
    panel: Snippet<[string]>;
  } = $props();

  // Default-select the first tab via $effect so the reactive value of `tabs`
  // is observed (Svelte 5 warns about reading a prop outside of a closure).
  $effect(() => {
    if (!active && tabs.length > 0) active = tabs[0].id;
  });

  function activate(id: string) {
    active = id;
  }
  function onKey(e: KeyboardEvent, i: number) {
    if (e.key === 'ArrowRight') {
      e.preventDefault();
      activate(tabs[(i + 1) % tabs.length].id);
    } else if (e.key === 'ArrowLeft') {
      e.preventDefault();
      activate(tabs[(i - 1 + tabs.length) % tabs.length].id);
    }
  }
</script>

<div role="tablist" class="list">
  {#each tabs as t, i (t.id)}
    <button
      role="tab"
      type="button"
      class="tab"
      aria-selected={t.id === active}
      tabindex={t.id === active ? 0 : -1}
      onclick={() => activate(t.id)}
      onkeydown={(e) => onKey(e, i)}
    >
      {t.label}
    </button>
  {/each}
</div>

<div role="tabpanel" class="panel">
  {#if active}{@render panel(active)}{/if}
</div>

<style>
  .list {
    display: flex;
    gap: var(--space-1);
    border-bottom: var(--border-width) solid var(--color-border-default);
    margin-bottom: var(--space-4);
  }
  .tab {
    appearance: none;
    background: transparent;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    padding: var(--space-2) var(--space-3);
    font: inherit;
    font-size: var(--text-sm);
    border-bottom: var(--border-width-emphasis) solid transparent;
    margin-bottom: -1px;
    transition: color var(--duration-fast), border-color var(--duration-fast);
  }
  .tab:hover { color: var(--color-text-primary); }
  .tab[aria-selected='true'] {
    color: var(--color-text-primary);
    border-bottom-color: var(--color-brand-600);
  }
</style>
