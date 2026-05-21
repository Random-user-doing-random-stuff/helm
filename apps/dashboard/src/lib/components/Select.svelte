<script lang="ts">
  type Size = 'sm' | 'md' | 'lg';

  let {
    value = $bindable<string>(''),
    options,
    size = 'md',
    disabled = false,
    placeholder,
    name,
    id,
    onchange
  }: {
    value?: string;
    options: { value: string; label: string }[];
    size?: Size;
    disabled?: boolean;
    placeholder?: string;
    name?: string;
    id?: string;
    onchange?: (e: Event) => void;
  } = $props();
</script>

<span class="wrap" data-size={size} data-disabled={disabled}>
  <select bind:value {disabled} {name} {id} {onchange}>
    {#if placeholder}
      <option value="" disabled selected>{placeholder}</option>
    {/if}
    {#each options as opt}
      <option value={opt.value}>{opt.label}</option>
    {/each}
  </select>
  <span class="chev" aria-hidden="true">▾</span>
</span>

<style>
  .wrap {
    position: relative;
    display: inline-flex;
    align-items: center;
    border: var(--border-width) solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-surface);
    transition: border-color var(--duration-fast), box-shadow var(--duration-fast);
  }
  .wrap[data-size='sm'] { height: 28px; }
  .wrap[data-size='md'] { height: 32px; }
  .wrap[data-size='lg'] { height: 40px; }
  .wrap:focus-within {
    border-color: var(--color-brand-600);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand-600) 18%, transparent);
  }
  select {
    appearance: none;
    border: none;
    outline: none;
    background: transparent;
    color: var(--color-text-primary);
    font: inherit;
    font-size: var(--text-sm);
    padding: 0 var(--space-6) 0 var(--space-3);
    min-width: 120px;
    cursor: pointer;
  }
  .wrap[data-disabled='true'] {
    background: var(--color-bg-subtle);
  }
  .wrap[data-disabled='true'] select { cursor: not-allowed; color: var(--color-text-tertiary); }
  .chev {
    position: absolute;
    right: var(--space-2);
    pointer-events: none;
    color: var(--color-text-tertiary);
    font-size: var(--text-xs);
  }
</style>
