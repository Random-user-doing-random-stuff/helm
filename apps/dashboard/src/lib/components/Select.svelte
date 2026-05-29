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
    onchange,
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

  // Auto-flip placement. When the control sits near the viewport bottom
  // (e.g. inside the floating dispatch bar on the fleet page), the menu
  // would render off-screen. Measure on open + on each option-count
  // change and pick top vs bottom — whichever has more space.
  let placement = $state<'bottom' | 'top'>('bottom');
  $effect(() => {
    if (!open || !wrap) return;
    // Reserve ~12 px gutter beyond the menu so the shadow doesn't kiss
    // the viewport edge. Using a clamped estimate of the menu height
    // (max 280 — same as the dropdown's CSS max-height).
    const menuH = Math.min(280, options.length * 32 + 8);
    const rect = wrap.getBoundingClientRect();
    const spaceBelow = window.innerHeight - rect.bottom - 12;
    const spaceAbove = rect.top - 12;
    placement = spaceBelow < menuH && spaceAbove > spaceBelow ? 'top' : 'bottom';
  });

  const selectedLabel = $derived(
    options.find((o) => o.value === value)?.label ?? placeholder ?? '',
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
    aria-activedescendant={open && highlighted >= 0 ? `${listboxId}-opt-${highlighted}` : undefined}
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
      data-placement={placement}
      role="listbox"
      tabindex="-1"
    >
      {#each options as opt, i (opt.value)}
        <li
          id={`${listboxId}-opt-${i}`}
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
  /* Cartography Select. Hairline control, sharp corners, mono-tinged
     dropdown popover with pop shadow. Match the Input focus halo so
     the two read as a family. */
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
    gap: var(--s-4);
    padding: 0 var(--s-3) 0 var(--s-4);
    background: transparent;
    border: 1px solid var(--line-2);
    border-radius: var(--r-1);
    color: var(--fg);
    font-family: var(--f-sans);
    font-size: var(--t-base);
    cursor: pointer;
    text-align: left;
    transition:
      border-color var(--d-fast) var(--ease-out),
      background var(--d-fast) var(--ease-out),
      box-shadow var(--d-fast) var(--ease-out);
  }
  .wrap[data-size='sm'] .control {
    height: 28px;
    font-size: var(--t-sm);
  }
  .wrap[data-size='md'] .control {
    height: 32px;
  }
  .wrap[data-size='lg'] .control {
    height: 38px;
  }

  .control:hover:not(:disabled) {
    border-color: var(--line-3);
    background: var(--bg-1);
  }
  .control[data-open='true'] {
    border-color: var(--accent);
    background: var(--bg-1);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  /* Focus indicator uses `outline` so it isn't clipped by parent
     overflow contexts (e.g. inside scrolling drawers or sticky
     filter bars). The accent box-shadow still appears when the
     dropdown is open. */
  .control:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .control[data-placeholder='true'] .value {
    color: var(--fg-3);
  }
  .control:disabled,
  .wrap[data-disabled='true'] .control {
    background: var(--bg-2);
    color: var(--fg-3);
    cursor: not-allowed;
    opacity: 0.6;
  }

  .value {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chev {
    color: var(--fg-3);
    flex-shrink: 0;
    display: inline-flex;
    transition: transform var(--d-fast) var(--ease-out);
  }
  .control[data-open='true'] .chev {
    transform: rotate(180deg);
    color: var(--accent);
  }

  .dropdown {
    position: absolute;
    left: 0;
    right: 0;
    margin: 0;
    padding: 4px;
    list-style: none;
    background: var(--bg-1);
    border: 1px solid var(--line-3);
    border-radius: var(--r-1);
    box-shadow: var(--shadow-pop);
    z-index: var(--z-dropdown);
    max-height: 280px;
    overflow: auto;
    animation: helm-fade-in 120ms var(--ease-out);
  }
  .dropdown[data-placement='bottom'] {
    top: calc(100% + 4px);
  }
  .dropdown[data-placement='top'] {
    bottom: calc(100% + 4px);
  }
  .option {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    padding: var(--s-3) var(--s-4) var(--s-3) var(--s-3);
    border-radius: var(--r-1);
    font-size: var(--t-base);
    color: var(--fg);
    cursor: pointer;
  }
  .option[data-highlighted='true'] {
    background: var(--bg-2);
  }
  .option[aria-selected='true'] {
    color: var(--accent);
  }
  .check {
    width: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--accent);
    flex-shrink: 0;
  }
  .opt-label {
    flex: 1;
    min-width: 0;
  }
</style>
