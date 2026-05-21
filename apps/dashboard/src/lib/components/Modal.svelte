<script lang="ts">
  import type { Snippet } from 'svelte';

  type Size = 'sm' | 'md' | 'lg';

  let {
    open = $bindable(false),
    title,
    size = 'md',
    onclose,
    closeOnBackdrop = true,
    body,
    footer
  }: {
    open?: boolean;
    title?: string;
    size?: Size;
    onclose?: () => void;
    closeOnBackdrop?: boolean;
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
    if (!closeOnBackdrop) return;
    if (e.target === e.currentTarget) close();
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="backdrop" onclick={onBackdrop} role="presentation">
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby={title ? 'modal-title' : undefined}
      data-size={size}
    >
      {#if title}
        <header>
          <h2 id="modal-title">{title}</h2>
          <button class="close" type="button" aria-label="Close" onclick={close}>✕</button>
        </header>
      {/if}
      <div class="body">{@render body()}</div>
      {#if footer}
        <footer>{@render footer()}</footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: color-mix(in srgb, var(--color-text-primary) 50%, transparent);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: var(--z-modal);
    padding: var(--space-6);
    animation: fade var(--duration-base) var(--ease-out);
  }
  @keyframes fade { from { opacity: 0 } to { opacity: 1 } }

  .dialog {
    background: var(--color-bg-surface);
    border-radius: var(--radius-lg);
    border: var(--border-width) solid var(--color-border-default);
    box-shadow: var(--shadow-lg);
    width: 100%;
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - var(--space-12));
    animation: rise var(--duration-base) var(--ease-out);
  }
  @keyframes rise { from { transform: translateY(8px); opacity: 0 } to { transform: none; opacity: 1 } }

  .dialog[data-size='sm'] { max-width: 360px; }
  .dialog[data-size='md'] { max-width: 520px; }
  .dialog[data-size='lg'] { max-width: 760px; }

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
  .close:hover { background: var(--color-bg-subtle); color: var(--color-text-primary); }

  .body {
    padding: var(--space-5);
    overflow: auto;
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
    .backdrop, .dialog { animation: none; }
  }
</style>
