<script lang="ts">
  import Icon from './Icon.svelte';
  import { Search } from '@lucide/svelte';

  /**
   * Mono cartography search field — used as a filter input across
   * pages (Fleet, Alerts, Audit, Device-detail commands). Self-contained:
   * leading search icon, hairline border, accent focus ring.
   */
  let {
    value = $bindable<string>(''),
    placeholder = 'filter',
    width = '260px',
    ariaLabel,
  }: {
    value?: string;
    placeholder?: string;
    width?: string;
    ariaLabel?: string;
  } = $props();
</script>

<div class="search" style:width>
  <Icon icon={Search} size="sm" />
  <input
    type="text"
    bind:value
    {placeholder}
    aria-label={ariaLabel ?? placeholder}
    autocomplete="off"
    spellcheck="false"
  />
</div>

<style>
  .search {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 var(--s-5);
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    color: var(--fg-3);
    background: transparent;
    transition: border-color var(--d-fast) var(--ease-out);
  }
  .search:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .search input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--fg);
    font-family: var(--f-mono);
    font-size: 12px;
    min-width: 0;
  }
  .search input::placeholder {
    color: var(--fg-3);
  }
</style>
