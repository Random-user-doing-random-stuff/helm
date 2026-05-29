<script lang="ts">
  import type { Component } from 'svelte';
  import Icon from './Icon.svelte';

  type Variant = 'ghost' | 'subtle' | 'danger';
  type Size = 'sm' | 'md' | 'lg';

  let {
    icon,
    label,
    variant = 'ghost',
    size = 'md',
    disabled = false,
    onclick,
  }: {
    icon: Component<{ size?: number; color?: string; strokeWidth?: number }>;
    label: string;
    variant?: Variant;
    size?: Size;
    disabled?: boolean;
    onclick?: (e: MouseEvent) => void;
  } = $props();

  const iconSize = $derived(size === 'sm' ? 'sm' : size === 'lg' ? 'lg' : 'md');
</script>

<button
  type="button"
  class="iconbtn"
  data-variant={variant}
  data-size={size}
  aria-label={label}
  title={label}
  {disabled}
  {onclick}
>
  <Icon {icon} size={iconSize} />
</button>

<style>
  .iconbtn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--duration-fast),
      color var(--duration-fast);
    padding: 0;
  }
  .iconbtn[data-size='sm'] {
    width: 24px;
    height: 24px;
  }
  .iconbtn[data-size='md'] {
    width: 32px;
    height: 32px;
  }
  .iconbtn[data-size='lg'] {
    width: 40px;
    height: 40px;
  }

  .iconbtn[data-variant='ghost']:hover:not(:disabled) {
    background: var(--color-bg-subtle);
    color: var(--color-text-primary);
  }
  .iconbtn[data-variant='subtle'] {
    background: var(--color-bg-subtle);
    color: var(--color-text-primary);
  }
  .iconbtn[data-variant='subtle']:hover:not(:disabled) {
    background: var(--color-bg-muted);
  }
  .iconbtn[data-variant='danger']:hover:not(:disabled) {
    background: var(--color-status-critical-bg);
    color: var(--color-status-critical);
  }
  .iconbtn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>
