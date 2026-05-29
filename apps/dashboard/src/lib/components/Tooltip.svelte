<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    label,
    placement = 'top',
    children,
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
  /* Cartography tooltip — small mono-uppercase stamp on a hairline pill.
     Reads against either theme without needing per-mode overrides. */
  .tip {
    position: absolute;
    background: var(--bg-2);
    color: var(--fg);
    border: 1px solid var(--line-3);
    font-family: var(--f-mono);
    font-size: 10px;
    font-weight: var(--weight-medium);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
    padding: 4px 8px;
    border-radius: var(--r-1);
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    box-shadow: var(--shadow-pop);
    transition: opacity var(--d-fast) var(--ease-out);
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
