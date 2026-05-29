<script lang="ts">
  import type { Snippet } from 'svelte';
  import { focusTrap } from '$lib/actions/focusTrap';

  type Side = 'right' | 'bottom';

  let {
    open = $bindable(false),
    side = 'right' as Side,
    title,
    onclose,
    body,
    footer,
  }: {
    open?: boolean;
    side?: Side;
    title?: string;
    onclose?: () => void;
    body: Snippet;
    footer?: Snippet;
  } = $props();

  function close() {
    open = false;
    onclose?.();
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) {
      e.preventDefault();
      close();
    }
  }
  function onBackdrop(e: MouseEvent) {
    if (e.target === e.currentTarget) close();
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="backdrop" data-side={side} onclick={onBackdrop} role="presentation">
    <div
      class="drawer"
      data-side={side}
      aria-modal="true"
      role="dialog"
      tabindex="-1"
      use:focusTrap
    >
      {#if title}
        <header>
          <h2>{title}</h2>
          <button class="close" type="button" aria-label="Close" onclick={close}>✕</button>
        </header>
      {/if}
      <div class="body">{@render body()}</div>
      {#if footer}<footer>{@render footer()}</footer>{/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: color-mix(in srgb, var(--color-text-primary) 30%, transparent);
    z-index: var(--z-overlay);
    display: flex;
  }
  .backdrop[data-side='right'] {
    justify-content: flex-end;
  }
  .backdrop[data-side='bottom'] {
    align-items: flex-end;
  }

  .drawer {
    background: var(--color-bg-surface);
    border: var(--border-width) solid var(--color-border-default);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    animation: slide var(--duration-base) var(--ease-out);
  }
  .drawer[data-side='right'] {
    width: min(560px, 100vw);
    height: 100vh;
    border-right: none;
    border-top: none;
    border-bottom: none;
  }
  .drawer[data-side='bottom'] {
    width: 100vw;
    max-height: 80vh;
    border-left: none;
    border-right: none;
    border-bottom: none;
  }
  @keyframes slide {
    from {
      transform: translateX(20px);
      opacity: 0;
    }
    to {
      transform: none;
      opacity: 1;
    }
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-4) var(--space-5);
    border-bottom: var(--border-width) solid var(--color-border-default);
  }
  h2 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
  }
  .close {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--color-text-tertiary);
    font-size: var(--text-md);
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
  }
  .close:hover {
    background: var(--color-bg-subtle);
    color: var(--color-text-primary);
  }
  .body {
    flex: 1;
    overflow: auto;
    padding: var(--space-5);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-5);
    border-top: var(--border-width) solid var(--color-border-default);
    background: var(--color-bg-subtle);
  }

  @media (prefers-reduced-motion: reduce) {
    .drawer {
      animation: none;
    }
  }
</style>
