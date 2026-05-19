<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tone = 'neutral' | 'brand' | 'success' | 'warn' | 'danger' | 'info';
  type Size = 'sm' | 'md';
  type Variant = 'solid' | 'subtle' | 'outline';

  let {
    tone = 'neutral',
    size = 'md',
    variant = 'subtle',
    mono = false,
    children
  }: {
    tone?: Tone;
    size?: Size;
    variant?: Variant;
    mono?: boolean;
    children: Snippet;
  } = $props();
</script>

<span class="badge" data-tone={tone} data-size={size} data-variant={variant} class:mono>
  {@render children()}
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    border-radius: var(--radius-sm);
    font-weight: var(--weight-medium);
    border: var(--border-width) solid transparent;
  }
  .badge[data-size='sm'] {
    height: 18px;
    padding: 0 var(--space-2);
    font-size: var(--text-2xs);
  }
  .badge[data-size='md'] {
    height: 22px;
    padding: 0 var(--space-2);
    font-size: var(--text-xs);
  }
  .badge.mono {
    font-family: var(--font-mono);
  }

  .badge[data-variant='subtle'][data-tone='neutral'] {
    background: var(--color-bg-subtle);
    color: var(--color-text-secondary);
  }
  .badge[data-variant='subtle'][data-tone='brand'] {
    background: var(--color-brand-50);
    color: var(--color-brand-700);
  }
  .badge[data-variant='subtle'][data-tone='success'] {
    background: var(--color-status-online-bg);
    color: var(--color-status-online);
  }
  .badge[data-variant='subtle'][data-tone='warn'] {
    background: var(--color-status-degraded-bg);
    color: var(--color-status-degraded);
  }
  .badge[data-variant='subtle'][data-tone='danger'] {
    background: var(--color-status-critical-bg);
    color: var(--color-status-critical);
  }
  .badge[data-variant='subtle'][data-tone='info'] {
    background: var(--color-brand-50);
    color: var(--color-brand-600);
  }

  .badge[data-variant='outline'] {
    background: transparent;
    border-color: var(--color-border-default);
    color: var(--color-text-secondary);
  }
</style>
