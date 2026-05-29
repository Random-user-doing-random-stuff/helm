<script lang="ts">
  // Time-range picker: a row of preset chips + a "Custom…" option.
  // Returns a `{ from, to }` pair (epoch seconds). We deliberately do NOT
  // ship a full calendar widget — for fleet management dashboards, presets
  // are 95% of the use cases.

  import Input from './Input.svelte';

  export type Range = { from: number; to: number };

  type Preset = { id: string; label: string; minutes: number };

  const PRESETS: Preset[] = [
    { id: '5m', label: '5 min', minutes: 5 },
    { id: '1h', label: '1 h', minutes: 60 },
    { id: '6h', label: '6 h', minutes: 360 },
    { id: '24h', label: '24 h', minutes: 1440 },
    { id: '7d', label: '7 d', minutes: 10080 },
    { id: '30d', label: '30 d', minutes: 43200 },
  ];

  let {
    // `no-useless-assignment` misfires here: a $bindable default is the value
    // used when the parent doesn't bind, not a dead store overwritten later.
    // eslint-disable-next-line no-useless-assignment
    value = $bindable<Range | null>(null),
    preset = $bindable<string>('1h'),
    onchange,
  }: {
    value?: Range | null;
    preset?: string;
    onchange?: (range: Range, preset: string) => void;
  } = $props();

  let customOpen = $state(false);
  let customFrom = $state('');
  let customTo = $state('');

  function applyPreset(p: Preset) {
    const now = Math.floor(Date.now() / 1000);
    const range = { from: now - p.minutes * 60, to: now };
    preset = p.id;
    value = range;
    customOpen = false;
    onchange?.(range, p.id);
  }

  function applyCustom() {
    const fromTs = Date.parse(customFrom) / 1000;
    const toTs = Date.parse(customTo) / 1000;
    if (Number.isNaN(fromTs) || Number.isNaN(toTs) || fromTs >= toTs) return;
    const range = { from: fromTs, to: toTs };
    preset = 'custom';
    value = range;
    onchange?.(range, 'custom');
  }
</script>

<div class="row" role="radiogroup" aria-label="Time range">
  {#each PRESETS as p (p.id)}
    <button
      type="button"
      role="radio"
      aria-checked={preset === p.id}
      class="chip"
      data-active={preset === p.id}
      onclick={() => applyPreset(p)}
    >
      {p.label}
    </button>
  {/each}
  <button
    type="button"
    role="radio"
    aria-checked={preset === 'custom'}
    class="chip"
    data-active={preset === 'custom'}
    onclick={() => (customOpen = !customOpen)}
  >
    Custom…
  </button>
</div>

{#if customOpen}
  <div class="custom">
    <label>
      <span>From</span>
      <Input bind:value={customFrom} type="text" placeholder="2026-05-20T10:00" />
    </label>
    <label>
      <span>To</span>
      <Input bind:value={customTo} type="text" placeholder="2026-05-20T18:00" />
    </label>
    <button type="button" class="apply" onclick={applyCustom}>Apply</button>
  </div>
{/if}

<style>
  .row {
    display: inline-flex;
    background: var(--color-bg-subtle);
    border-radius: var(--radius-md);
    padding: 2px;
    gap: 2px;
  }
  .chip {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-sm);
    font: inherit;
    font-size: var(--text-xs);
    color: var(--color-text-secondary);
    transition:
      background var(--duration-fast),
      color var(--duration-fast);
  }
  .chip:hover {
    color: var(--color-text-primary);
  }
  .chip[data-active='true'] {
    background: var(--color-bg-surface);
    color: var(--color-text-primary);
    box-shadow: var(--shadow-xs);
  }

  .custom {
    margin-top: var(--space-2);
    display: flex;
    gap: var(--space-2);
    align-items: end;
    padding: var(--space-3);
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
  }
  .custom label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    flex: 1;
  }
  .custom label span {
    font-size: var(--text-xs);
    color: var(--color-text-tertiary);
  }
  .apply {
    height: 32px;
    padding: 0 var(--space-4);
    border: none;
    background: var(--color-brand-600);
    color: var(--color-text-inverse);
    border-radius: var(--radius-md);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }
  .apply:hover {
    background: var(--color-brand-700);
  }
</style>
