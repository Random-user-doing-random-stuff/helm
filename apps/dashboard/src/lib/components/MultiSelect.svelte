<script lang="ts">
  // MultiSelect: chips inside an input, dropdown of selectable options.
  // Each selected option shows as a removable chip; remaining options are
  // shown in a filtered dropdown. Keyboard accessible.

  import Icon from './Icon.svelte';
  import { X, ChevronDown } from '@lucide/svelte';

  export type Option = { value: string; label: string };

  let {
    options,
    selected = $bindable<string[]>([]),
    placeholder = 'Select…',
    onchange,
  }: {
    options: Option[];
    selected?: string[];
    placeholder?: string;
    onchange?: (selected: string[]) => void;
  } = $props();

  let open = $state(false);
  let query = $state('');
  // bind:this ref must be $state in Svelte 5 so reads after binding
  // see the latest value.
  let wrap = $state<HTMLDivElement | undefined>(undefined);

  const visible = $derived(
    options.filter((o) => {
      if (selected.includes(o.value)) return false;
      if (!query) return true;
      return o.label.toLowerCase().includes(query.toLowerCase());
    }),
  );

  const selectedOpts = $derived(
    selected.map((v) => options.find((o) => o.value === v)).filter(Boolean) as Option[],
  );

  function toggle(value: string) {
    if (selected.includes(value)) {
      selected = selected.filter((v) => v !== value);
    } else {
      selected = [...selected, value];
    }
    onchange?.(selected);
    query = '';
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Backspace' && query === '' && selected.length > 0) {
      e.preventDefault();
      toggle(selected[selected.length - 1]);
    } else if (e.key === 'Escape') {
      open = false;
    } else if (e.key === 'Enter' && visible.length > 0) {
      e.preventDefault();
      toggle(visible[0].value);
    }
  }

  function onClickOutside(e: MouseEvent) {
    if (wrap && !wrap.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onclick={onClickOutside} />

<div class="wrap" bind:this={wrap}>
  <div
    class="control"
    data-open={open}
    role="combobox"
    aria-expanded={open}
    aria-controls="multiselect-listbox"
    aria-haspopup="listbox"
    tabindex="-1"
    onclick={() => (open = true)}
    onkeydown={() => (open = true)}
  >
    {#each selectedOpts as opt (opt.value)}
      <span class="chip">
        {opt.label}
        <button
          type="button"
          aria-label={`Remove ${opt.label}`}
          onclick={(e) => {
            e.stopPropagation();
            toggle(opt.value);
          }}
        >
          <Icon icon={X} size="xs" />
        </button>
      </span>
    {/each}
    <input
      type="text"
      bind:value={query}
      placeholder={selected.length === 0 ? placeholder : ''}
      onfocus={() => (open = true)}
      onkeydown={onKey}
      aria-autocomplete="list"
    />
    <span class="chev" aria-hidden="true"><Icon icon={ChevronDown} size="sm" /></span>
  </div>

  {#if open && visible.length > 0}
    <ul id="multiselect-listbox" class="dropdown" role="listbox">
      {#each visible as opt (opt.value)}
        <li
          role="option"
          aria-selected="false"
          class="option"
          onclick={() => toggle(opt.value)}
          onkeydown={(e) => e.key === 'Enter' && toggle(opt.value)}
          tabindex="0"
        >
          {opt.label}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .control {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-1);
    min-height: 32px;
    padding: 4px var(--space-3);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
    cursor: text;
  }
  .control[data-open='true'] {
    border-color: var(--color-brand-600);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand-600) 18%, transparent);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    background: var(--color-brand-50);
    color: var(--color-brand-700);
    padding: 2px var(--space-2);
    border-radius: var(--radius-sm);
    font-size: var(--text-xs);
  }
  .chip button {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: inherit;
    padding: 0;
    display: inline-flex;
  }
  .chip button:hover {
    color: var(--color-status-critical);
  }
  input {
    flex: 1;
    min-width: 80px;
    border: none;
    outline: none;
    background: transparent;
    font: inherit;
    font-size: var(--text-sm);
    color: var(--color-text-primary);
  }
  .chev {
    color: var(--color-text-tertiary);
    flex-shrink: 0;
  }
  .dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    right: 0;
    margin: 0;
    padding: var(--space-1);
    list-style: none;
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-md);
    z-index: var(--z-dropdown);
    max-height: 240px;
    overflow: auto;
  }
  .option {
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    cursor: pointer;
    color: var(--color-text-primary);
  }
  .option:hover,
  .option:focus-visible {
    background: var(--color-bg-subtle);
  }
</style>
