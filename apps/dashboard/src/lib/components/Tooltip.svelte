<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    label,
    placement = 'top',
    children
  }: {
    label: string;
    placement?: 'top' | 'bottom' | 'left' | 'right';
    children: Snippet;
  } = $props();
</script>

<span class="wrap">
  {@render children()}
  <span class="tip" role="tooltip" data-placement={placement}>{label}</span>
</span>

<style>
  .wrap {
    position: relative;
    display: inline-flex;
  }
  .tip {
    position: absolute;
    background: var(--color-text-primary);
    color: var(--color-text-inverse);
    font-size: var(--text-xs);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--duration-fast);
    z-index: var(--z-tooltip);
  }
  .tip[data-placement='top'] {
    bottom: calc(100% + var(--space-1));
    left: 50%;
    transform: translateX(-50%);
  }
  .tip[data-placement='bottom'] {
    top: calc(100% + var(--space-1));
    left: 50%;
    transform: translateX(-50%);
  }
  .tip[data-placement='left'] {
    right: calc(100% + var(--space-1));
    top: 50%;
    transform: translateY(-50%);
  }
  .tip[data-placement='right'] {
    left: calc(100% + var(--space-1));
    top: 50%;
    transform: translateY(-50%);
  }
  .wrap:hover .tip,
  .wrap:focus-within .tip {
    opacity: 1;
  }
</style>
