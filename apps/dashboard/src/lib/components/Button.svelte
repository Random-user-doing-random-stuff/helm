<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Cartography button. Squared corners, hairline borders, no shadow on
   * default surfaces (the accent button gets a tinted halo on hover).
   *
   * Variants:
   *   primary     — accent fill, accent-fg text. The page's one strong CTA.
   *   secondary   — hairline frame, inherits fg.
   *   ghost       — invisible until hover; for inline / row actions.
   *   destructive — hairline frame in --crit colour.
   *   link        — pure text link in --accent.
   *   stamp       — mono-uppercase terminal-style CTA. Used for `EXEC`,
   *                 `DISPATCH`, `ACK`. Hover flips the border + text to
   *                 accent. Looks like a printed command stamp.
   */
  type Variant = 'primary' | 'secondary' | 'ghost' | 'destructive' | 'link' | 'stamp';
  type Size = 'sm' | 'md' | 'lg';

  let {
    variant = 'primary',
    size = 'md',
    type = 'button',
    disabled = false,
    loading = false,
    fullWidth = false,
    onclick,
    children,
  }: {
    variant?: Variant;
    size?: Size;
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
    loading?: boolean;
    fullWidth?: boolean;
    onclick?: (e: MouseEvent) => void;
    children: Snippet;
  } = $props();
</script>

<button
  {type}
  data-variant={variant}
  data-size={size}
  data-fullwidth={fullWidth}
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
    gap: var(--s-3);
    border: 1px solid transparent;
    border-radius: var(--r-1);
    line-height: 1;
    cursor: pointer;
    white-space: nowrap;
    font-family: var(--f-sans);
    font-weight: var(--weight-medium);
    transition:
      background var(--d-fast) var(--ease-out),
      border-color var(--d-fast) var(--ease-out),
      color var(--d-fast) var(--ease-out);
  }
  button[data-fullwidth='true'] {
    width: 100%;
  }

  button[data-size='sm'] {
    height: 26px;
    padding: 0 var(--s-5);
    font-size: var(--t-xs);
  }
  button[data-size='md'] {
    height: 32px;
    padding: 0 var(--s-6);
    font-size: var(--t-sm);
  }
  button[data-size='lg'] {
    height: 40px;
    padding: 0 var(--s-7);
    font-size: var(--t-base);
  }

  /* ── primary ──────────────────────────────────────────────── */
  button[data-variant='primary'] {
    background: var(--accent);
    color: var(--accent-fg);
  }
  button[data-variant='primary']:hover:not(:disabled) {
    background: var(--accent-hover);
  }
  button[data-variant='primary']:active:not(:disabled) {
    background: var(--accent-press);
  }

  /* ── secondary ────────────────────────────────────────────── */
  button[data-variant='secondary'] {
    background: transparent;
    color: var(--fg);
    border-color: var(--line-2);
  }
  button[data-variant='secondary']:hover:not(:disabled) {
    background: var(--bg-1);
    border-color: var(--line-3);
  }

  /* ── ghost ────────────────────────────────────────────────── */
  button[data-variant='ghost'] {
    background: transparent;
    color: var(--fg-1);
  }
  button[data-variant='ghost']:hover:not(:disabled) {
    background: var(--bg-2);
    color: var(--fg);
  }

  /* ── destructive ──────────────────────────────────────────── */
  button[data-variant='destructive'] {
    background: transparent;
    color: var(--crit);
    border-color: rgba(255, 89, 69, 0.4);
  }
  button[data-variant='destructive']:hover:not(:disabled) {
    background: var(--crit-soft);
    border-color: var(--crit);
  }

  /* ── link ─────────────────────────────────────────────────── */
  button[data-variant='link'] {
    background: transparent;
    color: var(--accent);
    padding: 0;
    height: auto;
    border: none;
  }
  button[data-variant='link']:hover:not(:disabled) {
    text-decoration: underline;
  }

  /* ── stamp ────────────────────────────────────────────────── */
  button[data-variant='stamp'] {
    background: transparent;
    color: var(--fg-2);
    border-color: var(--line);
    font-family: var(--f-mono);
    text-transform: uppercase;
    letter-spacing: var(--tr-wider);
  }
  button[data-variant='stamp']:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  /* ── shared focus + disabled ─────────────────────────────── */
  button:focus-visible {
    outline: none;
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--accent);
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .spinner {
    width: 12px;
    height: 12px;
    border: 1.5px solid currentColor;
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
