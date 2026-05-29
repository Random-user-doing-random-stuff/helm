<script lang="ts">
  // Combobox: single-value search-and-select. Behaves like a <select> for
  // long option lists (devices, tags) where scrolling isn't acceptable.

  import Icon from './Icon.svelte';
  import { ChevronDown, X } from '@lucide/svelte';

  export type Option = { value: string; label: string };

  let {
    options,
    value = $bindable<string>(''),
    placeholder = 'Select…',
    clearable = true,
    onchange,
  }: {
    options: Option[];
    value?: string;
    placeholder?: string;
    clearable?: boolean;
    onchange?: (value: string) => void;
  } = $props();

  let open = $state(false);
  let query = $state('');
  let highlighted = $state(0);
  // bind:this ref must be $state in Svelte 5 so reads after binding
  // see the latest value.
  let wrap = $state<HTMLDivElement | undefined>(undefined);

  const selectedLabel = $derived(options.find((o) => o.value === value)?.label ?? '');

  const visible = $derived(
    options.filter((o) => {
      if (!query) return true;
      return o.label.toLowerCase().includes(query.toLowerCase());
    }),
  );

  function pick(opt: Option) {
    value = opt.value;
    onchange?.(opt.value);
    open = false;
    query = '';
  }

  function clear() {
    value = '';
    onchange?.('');
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      open = true;
      highlighted = Math.min(visible.length - 1, highlighted + 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      highlighted = Math.max(0, highlighted - 1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (open && visible[highlighted]) pick(visible[highlighted]);
      else open = true;
    } else if (e.key === 'Escape') {
      open = false;
    }
  }

  function onClickOutside(e: MouseEvent) {
    if (wrap && !wrap.contains(e.target as Node)) {
      open = false;
      query = '';
    }
  }
</script>

<svelte:window onclick={onClickOutside} />

<div class="wrap" bind:this={wrap}>
  <div
    class="control"
    data-open={open}
    role="combobox"
    aria-expanded={open}
    aria-controls="combobox-listbox"
    aria-haspopup="listbox"
    tabindex="-1"
    onclick={() => (open = true)}
    onkeydown={() => (open = true)}
  >
    <input
      type="text"
      value={open ? query : selectedLabel}
      placeholder={selectedLabel ? '' : placeholder}
      oninput={(e) => {
        query = (e.target as HTMLInputElement).value;
        open = true;
        highlighted = 0;
      }}
      onfocus={() => (open = true)}
      onkeydown={onKey}
      aria-autocomplete="list"
    />
    {#if value && clearable}
      <button
        type="button"
        class="clear"
        aria-label="Clear"
        onclick={(e) => {
          e.stopPropagation();
          clear();
        }}><Icon icon={X} size="xs" /></button
      >
    {/if}
    <span class="chev" aria-hidden="true"><Icon icon={ChevronDown} size="sm" /></span>
  </div>

  {#if open && visible.length > 0}
    <ul id="combobox-listbox" class="dropdown" role="listbox">
      {#each visible as opt, i (opt.value)}
        <li
          role="option"
          aria-selected={value === opt.value}
          data-highlighted={i === highlighted}
          class="option"
          onclick={() => pick(opt)}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              pick(opt);
            }
          }}
          onmouseenter={() => (highlighted = i)}
          tabindex="0"
        >
          {opt.label}
        </li>
      {/each}
    </ul>
  {:else if open && visible.length === 0}
    <div class="empty">No matches</div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .control {
    display: flex;
    align-items: center;
    height: 32px;
    padding: 0 var(--space-2) 0 var(--space-3);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
    gap: var(--space-1);
  }
  .control[data-open='true'] {
    border-color: var(--color-brand-600);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand-600) 18%, transparent);
  }
  input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text-primary);
    min-width: 0;
  }
  .clear,
  .chev {
    color: var(--color-text-tertiary);
    flex-shrink: 0;
  }
  .clear {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    padding: var(--space-1);
    border-radius: var(--radius-sm);
    display: inline-flex;
  }
  .clear:hover {
    background: var(--color-bg-subtle);
    color: var(--color-status-critical);
  }

  .dropdown,
  .empty {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    right: 0;
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
    z-index: var(--z-dropdown);
  }
  .dropdown {
    margin: 0;
    padding: var(--space-1);
    list-style: none;
    max-height: 240px;
    overflow: auto;
  }
  .empty {
    padding: var(--space-3);
    color: var(--color-text-tertiary);
    font-size: var(--text-sm);
  }
  .option {
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    cursor: pointer;
    color: var(--color-text-primary);
  }
  .option[data-highlighted='true'] {
    background: var(--color-bg-subtle);
  }
  .option[aria-selected='true'] {
    background: var(--color-brand-50);
    color: var(--color-brand-700);
  }
</style>
