<script lang="ts">
  import type { Snippet } from 'svelte';

  type Variant = 'primary' | 'secondary' | 'ghost' | 'destructive' | 'link';
  type Size = 'sm' | 'md' | 'lg';

  let {
    variant = 'primary',
    size = 'md',
    type = 'button',
    disabled = false,
    loading = false,
    onclick,
    children
  }: {
    variant?: Variant;
    size?: Size;
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
    loading?: boolean;
    onclick?: (e: MouseEvent) => void;
    children: Snippet;
  } = $props();
</script>

<button
  {type}
  data-variant={variant}
  data-size={size}
  disabled={disabled || loading}
  aria-busy={loading}
  {onclick}
>
  {#if loading}<span class="spinner" aria-hidden="true"></span>{/if}
  {@render children()}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-md);
    font-weight: var(--weight-medium);
    cursor: pointer;
    transition: background var(--duration-fast), border-color var(--duration-fast);
  }
  button[data-size='sm'] {
    height: 28px;
    padding: 0 var(--space-3);
    font-size: var(--text-xs);
  }
  button[data-size='md'] {
    height: 32px;
    padding: 0 var(--space-4);
    font-size: var(--text-sm);
  }
  button[data-size='lg'] {
    height: 40px;
    padding: 0 var(--space-5);
    font-size: var(--text-base);
  }
  button[data-variant='primary'] {
    background: var(--color-brand-600);
    color: var(--color-text-inverse);
  }
  button[data-variant='primary']:hover:not(:disabled) {
    background: var(--color-brand-700);
  }
  button[data-variant='secondary'] {
    background: var(--color-bg-surface);
    border-color: var(--color-border-default);
    color: var(--color-text-primary);
  }
  button[data-variant='secondary']:hover:not(:disabled) {
    background: var(--color-bg-subtle);
  }
  button[data-variant='ghost'] {
    background: transparent;
    color: var(--color-text-primary);
  }
  button[data-variant='ghost']:hover:not(:disabled) {
    background: var(--color-bg-subtle);
  }
  button[data-variant='destructive'] {
    background: var(--color-status-critical);
    color: var(--color-text-inverse);
  }
  button[data-variant='destructive']:hover:not(:disabled) {
    filter: brightness(0.9);
  }
  button[data-variant='link'] {
    background: transparent;
    color: var(--color-brand-600);
    padding: 0;
    height: auto;
  }
  button[data-variant='link']:hover:not(:disabled) {
    text-decoration: underline;
  }
  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .spinner {
    width: 12px;
    height: 12px;
    border: 2px solid currentColor;
    border-top-color: transparent;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
