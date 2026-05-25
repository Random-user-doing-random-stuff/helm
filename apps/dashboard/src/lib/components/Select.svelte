<script lang="ts">
  // Custom Select. Was a native <select>, but the OS-rendered open popup
  // is unreliable in dark mode across browsers — even with
  // `color-scheme: dark` set at the root, some Chromium builds still
  // paint the popup white. The fix is the same as MultiSelect: render
  // our own dropdown so it picks up the design tokens.
  //
  // Behaviour:
  //   - Click the control to toggle the dropdown.
  //   - ArrowUp / ArrowDown navigates; Enter selects; Escape closes.
  //   - Click outside closes.
  //   - Roles: combobox + listbox + option.
  //
  // Breaking change vs the old API: `onchange` now receives the new
  // value as a string, not a DOM Event. Existing callsites updated in
  // the same commit.

  import Icon from './Icon.svelte';
  import { ChevronDown, Check } from '@lucide/svelte';

  export type Option = { value: string; label: string };
  type Size = 'sm' | 'md' | 'lg';

  let {
    value = $bindable<string>(''),
    options,
    size = 'md',
    disabled = false,
    placeholder,
    onchange
  }: {
    value?: string;
    options: Option[];
    size?: Size;
    disabled?: boolean;
    placeholder?: string;
    onchange?: (value: string) => void;
  } = $props();

  let open = $state(false);
  let highlighted = $state<number>(-1);
  // Refs assigned via bind:this must be $state so dependent reads
  // (clickOutside, scrollHighlightedIntoView) see the latest binding.
  let wrap = $state<HTMLDivElement | undefined>(undefined);
  let dropdownEl = $state<HTMLUListElement | undefined>(undefined);
  const listboxId = $derived(`select-listbox-${Math.random().toString(36).slice(2, 8)}`);

  const selectedLabel = $derived(
    options.find((o) => o.value === value)?.label ?? placeholder ?? ''
  );

  function toggle() {
    if (disabled) return;
    open = !open;
    if (open) {
      // Highlight the currently-selected option, or the first one.
      const idx = options.findIndex((o) => o.value === value);
      highlighted = idx >= 0 ? idx : 0;
    }
  }

  function pick(opt: Option) {
    value = opt.value;
    onchange?.(opt.value);
    open = false;
  }

  function onKey(e: KeyboardEvent) {
    if (disabled) return;
    if (!open) {
      if (e.key === 'Enter' || e.key === ' ' || e.key === 'ArrowDown') {
        e.preventDefault();
        toggle();
      }
      return;
    }
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      highlighted = Math.min(options.length - 1, highlighted + 1);
      scrollHighlightedIntoView();
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      highlighted = Math.max(0, highlighted - 1);
      scrollHighlightedIntoView();
    } else if (e.key === 'Home') {
      e.preventDefault();
      highlighted = 0;
      scrollHighlightedIntoView();
    } else if (e.key === 'End') {
      e.preventDefault();
      highlighted = options.length - 1;
      scrollHighlightedIntoView();
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      if (options[highlighted]) pick(options[highlighted]);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      open = false;
    } else if (e.key === 'Tab') {
      open = false;
    }
  }

  function scrollHighlightedIntoView() {
    queueMicrotask(() => {
      const el = dropdownEl?.children[highlighted] as HTMLElement | undefined;
      // jsdom doesn't implement scrollIntoView; guard so tests don't blow up.
      el?.scrollIntoView?.({ block: 'nearest' });
    });
  }

  function onClickOutside(e: MouseEvent) {
    if (wrap && !wrap.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onclick={onClickOutside} />

<div class="wrap" bind:this={wrap} data-size={size} data-disabled={disabled}>
  <button
    type="button"
    class="control"
    data-open={open}
    data-placeholder={value === '' && !!placeholder}
    role="combobox"
    aria-expanded={open}
    aria-controls={listboxId}
    aria-haspopup="listbox"
    aria-disabled={disabled}
    {disabled}
    onclick={toggle}
    onkeydown={onKey}
  >
    <span class="value">{selectedLabel}</span>
    <span class="chev" aria-hidden="true"><Icon icon={ChevronDown} size="sm" /></span>
  </button>

  {#if open}
    <ul
      bind:this={dropdownEl}
      id={listboxId}
      class="dropdown"
      role="listbox"
      tabindex="-1"
    >
      {#each options as opt, i (opt.value)}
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
          tabindex="-1"
        >
          <span class="check">
            {#if value === opt.value}<Icon icon={Check} size="sm" />{/if}
          </span>
          <span class="opt-label">{opt.label}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
    display: inline-block;
    min-width: 120px;
  }
  .control {
    appearance: none;
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-2) 0 var(--space-3);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    color: var(--color-text-primary);
    font: inherit;
    font-size: var(--text-sm);
    cursor: pointer;
    text-align: left;
    transition: border-color var(--duration-fast), box-shadow var(--duration-fast);
  }
  .wrap[data-size='sm'] .control { height: 28px; }
  .wrap[data-size='md'] .control { height: 32px; }
  .wrap[data-size='lg'] .control { height: 40px; }

  .control:hover:not(:disabled) {
    border-color: var(--color-border-strong);
  }
  .control[data-open='true'],
  .control:focus-visible {
    outline: none;
    border-color: var(--color-brand-600);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand-600) 18%, transparent);
  }
  .control[data-placeholder='true'] .value { color: var(--color-text-tertiary); }
  .control:disabled,
  .wrap[data-disabled='true'] .control {
    background: var(--color-bg-subtle);
    color: var(--color-text-tertiary);
    cursor: not-allowed;
  }

  .value {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chev {
    color: var(--color-text-tertiary);
    flex-shrink: 0;
    display: inline-flex;
    transition: transform var(--duration-fast) var(--ease-out);
  }
  .control[data-open='true'] .chev { transform: rotate(180deg); }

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
    max-height: 280px;
    overflow: auto;
  }
  .option {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3) var(--space-2) var(--space-2);
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    color: var(--color-text-primary);
    cursor: pointer;
  }
  .option[data-highlighted='true'] {
    background: var(--color-bg-subtle);
  }
  .option[aria-selected='true'] {
    color: var(--color-brand-700);
  }
  .check {
    width: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--color-brand-600);
    flex-shrink: 0;
  }
  .opt-label { flex: 1; min-width: 0; }
</style>
