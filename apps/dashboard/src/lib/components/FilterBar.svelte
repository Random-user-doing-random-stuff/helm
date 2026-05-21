<script lang="ts">
  import Input from './Input.svelte';
  import Select from './Select.svelte';
  import Icon from './Icon.svelte';
  import { Search, X } from '@lucide/svelte';

  type SelectFilter = {
    id: string;
    label: string;
    value: string;
    options: { value: string; label: string }[];
  };

  let {
    query = $bindable(''),
    placeholder = 'Search…',
    selects = [] as SelectFilter[],
    onreset,
    onselect
  }: {
    query?: string;
    placeholder?: string;
    selects?: SelectFilter[];
    onreset?: () => void;
    onselect?: (id: string, value: string) => void;
  } = $props();

  const hasFilters = $derived(query.length > 0 || selects.some((s) => s.value !== ''));

  function clearAll() {
    query = '';
    for (const s of selects) onselect?.(s.id, '');
    onreset?.();
  }
</script>

<div class="bar">
  <div class="search">
    <Input
      bind:value={query}
      {placeholder}
      type="search"
      leading={search_icon}
      trailing={query ? clear_icon : undefined}
    />
  </div>
  {#each selects as s (s.id)}
    <Select
      value={s.value}
      options={[{ value: '', label: s.label }, ...s.options]}
      onchange={(e) => onselect?.(s.id, (e.target as HTMLSelectElement).value)}
    />
  {/each}
  {#if hasFilters}
    <button type="button" class="clear" onclick={clearAll}>Clear</button>
  {/if}
</div>

{#snippet search_icon()}
  <Icon icon={Search} size="sm" />
{/snippet}
{#snippet clear_icon()}
  <button class="x" type="button" onclick={() => (query = '')} aria-label="Clear search">
    <Icon icon={X} size="sm" />
  </button>
{/snippet}

<style>
  .bar {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    margin-bottom: var(--space-4);
    flex-wrap: wrap;
  }
  .search { flex: 1; min-width: 220px; max-width: 380px; }
  .clear {
    appearance: none;
    background: transparent;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    font: inherit;
    font-size: var(--text-sm);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
  }
  .clear:hover { background: var(--color-bg-subtle); color: var(--color-text-primary); }
  .x {
    appearance: none;
    background: transparent;
    border: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
    padding: 0;
  }
  .x:hover { color: var(--color-text-primary); }
</style>
