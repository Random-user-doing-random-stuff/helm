<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tab = { id: string; label: string };

  let {
    tabs,
    active = $bindable<string>(),
    panel,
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
  /* Cartography tabs — mono uppercase, accent underline on active.
     Mirrors the device-detail tabs in /devices/[id]. */
  .list {
    display: flex;
    gap: 0;
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s-6);
  }
  .tab {
    appearance: none;
    background: transparent;
    border: none;
    color: var(--fg-2);
    cursor: pointer;
    padding: var(--s-4) var(--s-6);
    font-family: var(--f-mono);
    font-size: 11px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
    transition:
      color var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .tab:hover {
    color: var(--fg);
  }
  .tab[aria-selected='true'] {
    color: var(--fg);
    border-bottom-color: var(--accent);
  }
</style>
