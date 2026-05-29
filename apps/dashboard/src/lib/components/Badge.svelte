<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  /**
   * Cartography badge. Squared corners, hairline tinted border, mono
   * uppercase tracked by default. Always sits at a small, terse weight —
   * the dashboard is dense, badges are everywhere, they should never
   * compete with content.
   *
   * Tones: the cartography set (`ok` / `warn` / `crit` / `info` / `neu`
   * / `accent`) is the canonical API; the legacy names from the
   * pre-cartography badge (`success` / `danger` / `brand` / `neutral`)
   * are accepted as aliases so existing call sites keep working.
   */
  type CartTone = 'ok' | 'warn' | 'crit' | 'info' | 'neu' | 'accent';
  type LegacyTone = 'success' | 'danger' | 'neutral' | 'brand';
  type Tone = CartTone | LegacyTone;
  type Size = 'sm' | 'md';

  let {
    tone = 'neu',
    size = 'md',
    mono = true,
    dot = false,
    icon,
    children,
  }: {
    tone?: Tone;
    size?: Size;
    mono?: boolean;
    dot?: boolean;
    icon?: Component<{ size?: number; color?: string; strokeWidth?: number }>;
    children: Snippet;
  } = $props();

  const normalised = $derived<CartTone>(
    tone === 'success'
      ? 'ok'
      : tone === 'danger'
        ? 'crit'
        : tone === 'neutral'
          ? 'neu'
          : tone === 'brand'
            ? 'accent'
            : tone,
  );
</script>

<span class="badge" data-tone={normalised} data-size={size} data-mono={mono}>
  {#if dot}
    <span class="dot" aria-hidden="true"></span>
  {/if}
  {#if icon}<Icon {icon} size="xs" />{/if}
  {@render children()}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 1px solid transparent;
    border-radius: var(--r-1);
    font-weight: var(--weight-medium);
    line-height: 1;
    white-space: nowrap;
  }
  .badge[data-size='sm'] {
    height: 18px;
    padding: 0 6px;
    font-size: 10px;
  }
  .badge[data-size='md'] {
    height: 20px;
    padding: 0 8px;
    font-size: 11px;
  }

  .badge[data-mono='true'] {
    font-family: var(--f-mono);
    text-transform: uppercase;
    letter-spacing: var(--tr-wide);
  }

  /* Each tone: tinted bg + matching fg + softer-tinted border. The
     border alpha is roughly the bg alpha × 3, which keeps it visible on
     either theme without overpowering. */
  .badge[data-tone='ok'] {
    background: var(--ok-soft);
    color: var(--ok);
    border-color: rgba(108, 227, 168, 0.3);
  }
  .badge[data-tone='warn'] {
    background: var(--warn-soft);
    color: var(--warn);
    border-color: rgba(242, 178, 63, 0.3);
  }
  .badge[data-tone='crit'] {
    background: var(--crit-soft);
    color: var(--crit);
    border-color: rgba(255, 89, 69, 0.3);
  }
  .badge[data-tone='info'] {
    background: var(--info-soft);
    color: var(--info);
    border-color: rgba(106, 184, 255, 0.3);
  }
  .badge[data-tone='neu'] {
    background: transparent;
    color: var(--fg-1);
    border-color: var(--line-2);
  }
  .badge[data-tone='accent'] {
    background: var(--accent-soft);
    color: var(--accent);
    border-color: var(--accent-edge);
  }

  .dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: currentColor;
    flex: none;
  }
</style>
