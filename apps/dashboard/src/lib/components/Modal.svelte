<script lang="ts">
  import type { Snippet } from 'svelte';
  import { focusTrap } from '$lib/actions/focusTrap';

  type Size = 'sm' | 'md' | 'lg';

  let {
    open = $bindable(false),
    title,
    size = 'md',
    onclose,
    closeOnBackdrop = true,
    body,
    footer,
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
      tabindex="-1"
      use:focusTrap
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
  /* Cartography modal: high-opacity backdrop, sharp-cornered dialog with
     a strong hairline border (line-3) and the modal shadow stop. No
     rounded body; the editorial feel comes from the title weight + the
     mono close button stamp. */
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.65);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: var(--z-modal);
    padding: var(--s-7);
    animation: helm-fade-in 120ms var(--ease-out);
  }

  .dialog {
    background: var(--bg-1);
    border-radius: var(--r-1);
    border: 1px solid var(--line-3);
    box-shadow: var(--shadow-modal);
    width: 100%;
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - var(--s-9));
    animation: helm-slide-up 200ms var(--ease-out);
  }

  .dialog[data-size='sm'] {
    max-width: 360px;
  }
  .dialog[data-size='md'] {
    max-width: 520px;
  }
  .dialog[data-size='lg'] {
    max-width: 760px;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--s-5) var(--s-6);
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font-family: var(--f-display);
    font-size: var(--t-md);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tr-tight);
    color: var(--fg);
  }
  .close {
    appearance: none;
    background: transparent;
    border: 1px solid transparent;
    cursor: pointer;
    color: var(--fg-3);
    font-family: var(--f-mono);
    font-size: 14px;
    /* 32x32 hit target — easier to click for low-precision users and
       gets close to the 44x44 mobile recommendation without disrupting
       the dense desktop topbar. */
    width: 32px;
    height: 32px;
    display: grid;
    place-items: center;
    border-radius: var(--r-1);
    transition:
      background var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out);
  }
  .close:hover {
    background: var(--bg-2);
    border-color: var(--line-2);
    color: var(--fg);
  }

  .body {
    padding: var(--s-6);
    overflow: auto;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--s-3);
    padding: var(--s-5) var(--s-6);
    border-top: 1px solid var(--line);
    background: var(--bg);
  }

  @media (prefers-reduced-motion: reduce) {
    .backdrop,
    .dialog {
      animation: none;
    }
  }
</style>
