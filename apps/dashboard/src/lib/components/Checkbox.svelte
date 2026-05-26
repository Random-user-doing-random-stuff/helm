<script lang="ts">
  // `indeterminate` is a DOM-only property (not a HTML attribute), so we set
  // it via an `$effect` on a bound input ref. `hideLabel` keeps the label
  // accessible (still rendered for screen readers via .sr-only) while
  // collapsing it visually — useful for compact rows / "select all" cells.
  let {
    checked = $bindable(false),
    label,
    hideLabel = false,
    indeterminate = false,
    disabled = false,
    onchange
  }: {
    checked?: boolean;
    label: string;
    hideLabel?: boolean;
    indeterminate?: boolean;
    disabled?: boolean;
    /** Receives the new checked value. */
    onchange?: (checked: boolean) => void;
  } = $props();

  let inputEl = $state<HTMLInputElement | undefined>(undefined);

  $effect(() => {
    if (inputEl) inputEl.indeterminate = indeterminate;
  });

  function handleChange(e: Event) {
    const v = (e.currentTarget as HTMLInputElement).checked;
    checked = v;
    onchange?.(v);
  }
</script>

<label class="row" data-disabled={disabled}>
  <input
    type="checkbox"
    bind:this={inputEl}
    bind:checked
    {disabled}
    onchange={handleChange}
  />
  <span class:sr-only={hideLabel}>{label}</span>
</label>

<style>
  .row {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
    font-size: var(--text-sm);
    color: var(--color-text-primary);
  }
  .row[data-disabled='true'] { cursor: not-allowed; color: var(--color-text-tertiary); }
  input {
    width: 16px;
    height: 16px;
    accent-color: var(--color-brand-600);
    cursor: inherit;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }
</style>
