<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    disabled = false,
    onchange
  }: {
    checked?: boolean;
    label: string;
    disabled?: boolean;
    onchange?: (e: Event) => void;
  } = $props();
</script>

<label class="row" data-disabled={disabled}>
  <input type="checkbox" bind:checked {disabled} {onchange} />
  <span>{label}</span>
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
</style>
