<script lang="ts">
  // Inline page-level alert. Distinct from <Toast> (transient, top-right
  // queue) and from <Modal> (blocking). Use when the message belongs to
  // a specific part of the page and must stay until acknowledged or fixed.

  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { Info, AlertTriangle, CircleAlert, CircleCheck, X } from '@lucide/svelte';

  type Kind = 'info' | 'success' | 'warn' | 'error';

  let {
    kind = 'info',
    title,
    dismissible = false,
    ondismiss,
    children,
    actions
  }: {
    kind?: Kind;
    title?: string;
    dismissible?: boolean;
    ondismiss?: () => void;
    children?: Snippet;
    actions?: Snippet;
  } = $props();

  const icon = $derived(
    { info: Info, success: CircleCheck, warn: AlertTriangle, error: CircleAlert }[kind]
  );

  const role = $derived(kind === 'error' ? 'alert' : 'status');
</script>

<aside class="banner" data-kind={kind} {role}>
  <span class="icon"><Icon {icon} size="md" /></span>
  <div class="body">
    {#if title}<strong>{title}</strong>{/if}
    {#if children}<div class="text">{@render children()}</div>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
  {#if dismissible}
    <button class="dismiss" type="button" aria-label="Dismiss" onclick={() => ondismiss?.()}>
      <Icon icon={X} size="sm" />
    </button>
  {/if}
</aside>

<style>
  .banner {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    border: var(--border-width) solid transparent;
    border-left-width: 3px;
  }
  .banner[data-kind='info'] {
    background: var(--color-brand-50);
    border-color: var(--color-brand-600);
    color: var(--color-text-primary);
  }
  .banner[data-kind='success'] {
    background: var(--color-status-online-bg);
    border-color: var(--color-status-online);
  }
  .banner[data-kind='warn'] {
    background: var(--color-status-degraded-bg);
    border-color: var(--color-status-degraded);
  }
  .banner[data-kind='error'] {
    background: var(--color-status-critical-bg);
    border-color: var(--color-status-critical);
  }

  .icon {
    flex-shrink: 0;
    margin-top: 2px;
  }
  .banner[data-kind='info'] .icon { color: var(--color-brand-600); }
  .banner[data-kind='success'] .icon { color: var(--color-status-online); }
  .banner[data-kind='warn'] .icon { color: var(--color-status-degraded); }
  .banner[data-kind='error'] .icon { color: var(--color-status-critical); }

  .body { flex: 1; min-width: 0; }
  strong {
    display: block;
    font-size: var(--text-sm);
    color: var(--color-text-primary);
  }
  .text {
    margin-top: var(--space-1);
    font-size: var(--text-sm);
    color: var(--color-text-secondary);
    line-height: var(--leading-base);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    flex-shrink: 0;
  }

  .dismiss {
    appearance: none;
    background: transparent;
    border: none;
    cursor: pointer;
    color: var(--color-text-tertiary);
    padding: var(--space-1);
    border-radius: var(--radius-sm);
    flex-shrink: 0;
  }
  .dismiss:hover { background: var(--color-bg-subtle); color: var(--color-text-primary); }
</style>
